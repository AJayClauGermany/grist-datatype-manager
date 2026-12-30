//! What functions do with the rows that they get.

use std::{iter, mem};

use ruff_python_ast::{
    Arguments, Expr, ExprCall, Identifier, Int, Parameters, visitor::Visitor as _,
};
use ruff_text_size::{Ranged as _, TextRange};

use super::{
    Fault, Reach, Slow,
    cost::{self, whole},
    evaluate::{Evaluator, SOME},
    names::is_known,
    shape::{Function, Shape, join},
    source::DOLLAR,
};
use crate::document::{Role, Table};

/// Functions of a formula that call each other are followed up to here.
const DEEPEST_CALL: u32 = 5;

impl<'a> Evaluator<'a> {
    pub(super) fn call(&mut self, call: &'a ExprCall) -> Shape<'a> {
        let line = self.source.line(call);
        for keyword in &call.arguments.keywords {
            if let Some(name) = &keyword.arg
                && name.starts_with(DOLLAR)
            {
                self.fault(Fault::Syntax {
                    line: self.source.line(keyword),
                    message: "The name before `=` must not start with `$`".to_owned(),
                });
            }
        }
        self.charge(cost::CALL);
        if let Expr::Name(name) = &*call.func
            && !self.names.contains_key(name.id.as_str())
            && self.document.table(&name.id).is_none()
            && is_known(&name.id)
        {
            return self.call_known(name.id.as_str(), &call.arguments, line);
        }
        match self.evaluate(&call.func) {
            Shape::Lookup { table, is_one } => {
                self.look_up(table, is_one, &call.arguments, call.range())
            }
            Shape::Method(result) => {
                self.charge(cost::LOOKUP);
                self.pass(&call.arguments);
                *result
            }
            Shape::Function(function) => {
                let arguments = self.arguments(&call.arguments);
                self.apply(function, arguments)
            }
            Shape::Unknown
            | Shape::Table(_)
            | Shape::Record(..)
            | Shape::Records(..)
            | Shape::List(..)
            | Shape::Tuple(_)
            | Shape::Finder(..) => {
                self.pass(&call.arguments);
                Shape::Unknown
            }
        }
    }

    /// Evaluates all arguments, and returns those without a name.
    pub(super) fn arguments(&mut self, arguments: &'a Arguments) -> Vec<Shape<'a>> {
        let values = arguments.args.iter();
        let values = values.map(|value| self.evaluate(value)).collect();
        for keyword in &arguments.keywords {
            self.evaluate(&keyword.value);
        }
        values
    }

    /// Passes arguments to something that may call them, if they are functions.
    fn pass(&mut self, arguments: &'a Arguments) -> Vec<Shape<'a>> {
        let values = self.arguments(arguments);
        for value in &values {
            if let Shape::Function(function) = value {
                self.repeat(SOME, |this| this.apply(*function, Vec::new()));
            }
        }
        values
    }

    /// Calls a function that the formula defines.
    fn apply(&mut self, function: Function<'a>, arguments: Vec<Shape<'a>>) -> Shape<'a> {
        if self.calls >= DEEPEST_CALL {
            return Shape::Unknown;
        }
        self.calls = self.calls.saturating_add(1);
        let names = self.names.clone();
        let result = match function {
            Function::Lambda(lambda) => {
                if let Some(parameters) = &lambda.parameters {
                    self.bind_parameters(parameters, arguments);
                }
                self.evaluate(&lambda.body)
            }
            Function::Definition(definition) => {
                self.bind_parameters(&definition.parameters, arguments);
                let returned = mem::take(&mut self.returned);
                self.visit_body(&definition.body);
                join(mem::replace(&mut self.returned, returned))
            }
        };
        self.names = names;
        self.calls = self.calls.saturating_sub(1);
        result
    }

    fn bind_parameters(&mut self, parameters: &'a Parameters, arguments: Vec<Shape<'a>>) {
        let arguments = arguments.into_iter().chain(iter::repeat(Shape::Unknown));
        for (parameter, argument) in parameters.iter_non_variadic_params().zip(arguments) {
            self.names.insert(parameter.name().as_str(), argument);
        }
        for rest in [&parameters.vararg, &parameters.kwarg]
            .into_iter()
            .flatten()
        {
            self.names.insert(rest.name.as_str(), Shape::Unknown);
        }
    }

    /// Calls a function of Python or Grist.
    fn call_known(&mut self, name: &'a str, arguments: &'a Arguments, line: u32) -> Shape<'a> {
        match name {
            "IF" => {
                let mut values = self.arguments(arguments);
                values.drain(..values.len().min(1));
                join(values)
            }
            "IFERROR" | "PEEK" => join(self.arguments(arguments)),
            "max" | "min" | "next" if arguments.args.len() == 1 || name == "next" => {
                self.for_each(arguments, line).0
            }
            "sorted" | "list" | "set" | "frozenset" | "tuple" | "reversed" | "iter" => {
                let (entry, size) = self.for_each(arguments, line);
                Shape::List(Box::new(entry), size)
            }
            "sum" | "any" | "all" => {
                self.for_each(arguments, line);
                Shape::Unknown
            }
            "enumerate" => {
                let (entry, size) = self.for_each(arguments, line);
                Shape::List(Box::new(Shape::Tuple(vec![Shape::Unknown, entry])), size)
            }
            "zip" => {
                let values = self.arguments(arguments);
                let values = values
                    .into_iter()
                    .map(|value| self.go_on(value, line, None));
                let (entries, sizes): (Vec<_>, Vec<_>) = values.unzip();
                let size = sizes.into_iter().reduce(f64::min).unwrap_or(0.0);
                Shape::List(Box::new(Shape::Tuple(entries)), size)
            }
            "filter" | "map" => {
                let mut values = self.arguments(arguments).into_iter();
                let function = values.next();
                let values = values.next().unwrap_or(Shape::Unknown);
                let (entry, size) = self.go_on(values, line, None);
                let result = match function {
                    Some(Shape::Function(function)) => {
                        self.repeat(size, |this| this.apply(function, vec![entry.clone()]))
                    }
                    _ => Shape::Unknown,
                };
                let entry = if name == "map" { result } else { entry };
                Shape::List(Box::new(entry), size)
            }
            "range" => {
                self.arguments(arguments);
                let size = match &*arguments.args {
                    [Expr::NumberLiteral(size)] => size.value.as_int().and_then(Int::as_i32),
                    _ => None,
                };
                Shape::List(
                    Box::new(Shape::Unknown),
                    size.map_or(SOME, |size| f64::from(size.max(0))),
                )
            }
            "VLOOKUP" => self.look_up_with_function(arguments, line),
            "PREVIOUS" | "NEXT" | "RANK" => self.find_neighbour(name, arguments, line),
            "RECORD" => {
                let values = self.arguments(arguments);
                self.read_records(values.first(), line);
                Shape::Unknown
            }
            "DATEVALUE" => {
                self.charge(cost::PARSE_DATE);
                self.slow(Slow::Function {
                    line,
                    name: name.to_owned(),
                });
                self.arguments(arguments);
                Shape::Unknown
            }
            "NOW" | "TODAY" => {
                self.charge(cost::CLOCK);
                self.slow(Slow::Clock { line });
                self.arguments(arguments);
                Shape::Unknown
            }
            "REQUEST" => {
                self.slow(Slow::Network { line });
                self.arguments(arguments);
                Shape::Unknown
            }
            _ => {
                for value in self.pass(arguments) {
                    if let Shape::Records(_, _, size) | Shape::List(_, size) = value
                        && name.starts_with(|c: char| c.is_ascii_uppercase())
                    {
                        self.charge(cost::STATISTIC_STEP.mul_add(size, cost::STATISTIC));
                    }
                }
                Shape::Unknown
            }
        }
    }

    /// Goes through the first argument, and calls `key` for each entry.
    fn for_each(&mut self, arguments: &'a Arguments, line: u32) -> (Shape<'a>, f64) {
        let mut values = arguments.args.iter();
        let mut values = values.by_ref().map(|value| self.evaluate(value));
        let first = values.next().unwrap_or(Shape::Unknown);
        values.for_each(drop);
        let (entry, size) = self.go_on(first, line, None);
        for keyword in &arguments.keywords {
            if let Shape::Function(function) = self.evaluate(&keyword.value) {
                self.repeat(size, |this| this.apply(function, vec![entry.clone()]));
            }
        }
        (entry, size)
    }

    fn look_up(
        &mut self,
        table: &'a Table,
        is_one: bool,
        arguments: &'a Arguments,
        range: TextRange,
    ) -> Shape<'a> {
        let line = self.source.line(&range);
        self.charge(cost::LOOKUP);
        if self.is_in_loop {
            self.slow(Slow::LookupInLoop {
                line,
                table: table.name.clone(),
                times: whole(self.times),
            });
        } else {
            let lookup = self.source.text(range);
            let first = *self.lookups.entry(lookup.clone()).or_insert(range);
            if first != range {
                self.slow(Slow::RepeatedLookup { line, lookup });
            }
        }
        for value in &arguments.args {
            self.evaluate(value);
        }
        let mut is_everything = true;
        let mut most_distinct = 1;
        for keyword in &arguments.keywords {
            match keyword.arg.as_ref().map(Identifier::as_str) {
                Some("order_by" | "sort_by") => self.read_named(table, &keyword.value, line),
                Some(name) => {
                    is_everything = false;
                    if !name.starts_with(DOLLAR)
                        && let Some(column) =
                            self.read(table, name, Reach::Lookup, self.source.line(keyword))
                    {
                        most_distinct = most_distinct.max(column.cells.distinct);
                    }
                    self.evaluate(&keyword.value);
                }
                None => {
                    is_everything = false;
                    self.evaluate(&keyword.value);
                }
            }
        }
        if is_one {
            Shape::Record(table, Reach::Lookup)
        } else if is_everything {
            Shape::Records(table, Reach::Table, f64::from(table.rows))
        } else {
            let size = f64::from(table.rows) / f64::from(most_distinct);
            Shape::Records(table, Reach::Lookup, size)
        }
    }

    /// `VLOOKUP(Table, Column=value)` is another way to write `lookupOne`.
    fn look_up_with_function(&mut self, arguments: &'a Arguments, line: u32) -> Shape<'a> {
        match self.arguments(arguments).into_iter().next() {
            Some(Shape::Table(table)) => {
                self.charge(cost::LOOKUP);
                for keyword in &arguments.keywords {
                    if let Some(name) = &keyword.arg {
                        self.read(table, name.as_str(), Reach::Lookup, line);
                    }
                }
                Shape::Record(table, Reach::Lookup)
            }
            Some(_) | None => Shape::Unknown,
        }
    }

    /// `PREVIOUS`, `NEXT` and `RANK` sort the rows of a table.
    fn find_neighbour(&mut self, name: &'a str, arguments: &'a Arguments, line: u32) -> Shape<'a> {
        let mut values = arguments.args.iter();
        let row = values.next().map(|value| self.evaluate(value));
        for value in values {
            self.evaluate(value);
        }
        let table = match row {
            Some(Shape::Record(table, _)) => table,
            Some(_) | None => self.table,
        };
        for keyword in &arguments.keywords {
            match keyword.arg.as_ref().map(Identifier::as_str) {
                Some("group_by" | "order_by") => self.read_named(table, &keyword.value, line),
                Some(_) | None => {
                    self.evaluate(&keyword.value);
                }
            }
        }
        if name == "RANK" {
            self.charge(cost::RANK);
            Shape::Unknown
        } else {
            self.charge(cost::NEIGHBOUR);
            self.slow(Slow::Function {
                line,
                name: name.to_owned(),
            });
            Shape::Record(table, Reach::Lookup)
        }
    }

    /// Reads columns whose names are given as text, such as `order_by=("Status", "-Date")`.
    fn read_named(&mut self, table: &'a Table, names: &'a Expr, line: u32) {
        if let Expr::StringLiteral(name) = names {
            let name = name.value.to_str();
            let name = name.strip_prefix('-').unwrap_or(name);
            self.read(table, name, Reach::Lookup, line);
        } else if let Expr::Tuple(tuple) = names {
            for name in &tuple.elts {
                self.read_named(table, name, line);
            }
        } else {
            self.evaluate(names);
        }
    }

    /// `RECORD` turns whole rows into something that can be shown.
    fn read_records(&mut self, value: Option<&Shape<'a>>, line: u32) {
        let (table, reach, size) = match value {
            Some(Shape::Record(table, reach)) => (*table, *reach, 1.0),
            Some(Shape::Records(table, reach, size)) => (*table, *reach, *size),
            Some(_) | None => return,
        };
        self.slow(Slow::WholeRecord { line });
        let own = self.column;
        let columns = table
            .columns
            .iter()
            .filter(|column| column.role == Role::Content && column.name != own);
        let mut time = cost::RECORD;
        for column in columns {
            time += cost::RECORD_COLUMN;
            self.read(table, &column.name, reach, line);
        }
        self.charge(time * size);
    }
}
