//! Follows what a formula does, without running it. Both branches of a condition count, and a loop
//! counts once for each row that it goes through.

use std::{collections::HashMap, slice};

use ruff_python_ast::{
    BoolOp, CmpOp, Comprehension, Expr, ExprSubscript, Stmt, StmtFor,
    helpers::any_over_expr,
    visitor::{Visitor, walk_expr, walk_stmt},
};
use ruff_text_size::{Ranged as _, TextRange};

use super::{
    Analysis, Fault, Reach, Slow, cost,
    names::{Defined, is_known},
    shape::{Function, Shape, join},
    source::{DOLLAR, Source},
};
use crate::document::{Column, Document, Kind, Table};

/// How often a loop runs if there is nothing to tell.
pub(super) const SOME: f64 = 10.0;
/// Parts that are looked at, before giving up on a formula whose functions call each other.
const PATIENCE: u32 = 200_000;

/// Goes through a formula, and collects what it finds.
pub(super) struct Evaluator<'a> {
    pub(super) document: &'a Document,
    pub(super) table: &'a Table,
    pub(super) column: &'a str,
    pub(super) source: &'a Source,
    pub(super) defined: Defined<'a>,
    pub(super) names: HashMap<&'a str, Shape<'a>>,
    pub(super) returned: Vec<Shape<'a>>,
    /// The text of each lookup, and where it was first.
    pub(super) lookups: HashMap<String, TextRange>,
    /// How often this part runs, for each row.
    pub(super) times: f64,
    pub(super) is_in_loop: bool,
    pub(super) calls: u32,
    pub(super) patience: u32,
    pub(super) analysis: Analysis,
}

pub(super) fn evaluate(
    document: &Document,
    table: &Table,
    column: &str,
    source: &Source,
) -> Analysis {
    let mut evaluator = Evaluator {
        document,
        table,
        column,
        source,
        defined: Defined::find(source),
        names: HashMap::new(),
        returned: Vec::new(),
        lookups: HashMap::new(),
        times: 1.0,
        is_in_loop: false,
        calls: 0,
        patience: PATIENCE,
        analysis: Analysis::default(),
    };
    evaluator.charge(cost::CELL);
    evaluator.visit_body(&source.body);
    evaluator.analysis
}

impl<'a> Visitor<'a> for Evaluator<'a> {
    fn visit_expr(&mut self, expression: &'a Expr) {
        self.evaluate(expression);
    }

    fn visit_stmt(&mut self, statement: &'a Stmt) {
        self.execute(statement);
    }
}

impl<'a> Evaluator<'a> {
    pub(super) const fn charge(&mut self, time: f64) {
        self.analysis.time = time.mul_add(self.times, self.analysis.time);
    }

    pub(super) fn fault(&mut self, fault: Fault) {
        self.analysis.faults.insert(fault);
    }

    pub(super) fn slow(&mut self, slow: Slow) {
        self.analysis.slow.insert(slow);
    }

    /// Does something as often as a loop would.
    pub(super) fn repeat<T>(&mut self, times: f64, work: impl FnOnce(&mut Self) -> T) -> T {
        let before = (self.times, self.is_in_loop);
        self.times *= times;
        self.is_in_loop = true;
        let result = work(self);
        (self.times, self.is_in_loop) = before;
        result
    }

    fn execute(&mut self, statement: &'a Stmt) {
        match statement {
            Stmt::Assign(assign) => {
                let value = self.evaluate(&assign.value);
                for target in &assign.targets {
                    self.bind(target, value.clone());
                }
            }
            Stmt::AugAssign(assign) => {
                self.evaluate(&assign.value);
                self.bind(&assign.target, Shape::Unknown);
            }
            Stmt::AnnAssign(assign) => {
                if let Some(value) = &assign.value {
                    let value = self.evaluate(value);
                    self.bind(&assign.target, value);
                }
            }
            Stmt::Return(returned) => {
                if let Some(value) = &returned.value {
                    let value = self.evaluate(value);
                    self.returned.push(value);
                }
            }
            Stmt::For(repeated) => self.go_through(repeated),
            Stmt::While(repeated) => {
                self.repeat(SOME, |this| {
                    this.evaluate(&repeated.test);
                    this.visit_body(&repeated.body);
                });
                self.visit_body(&repeated.orelse);
            }
            Stmt::With(with) => {
                for item in &with.items {
                    self.evaluate(&item.context_expr);
                    if let Some(target) = &item.optional_vars {
                        self.bind(target, Shape::Unknown);
                    }
                }
                self.visit_body(&with.body);
            }
            Stmt::FunctionDef(function) => {
                self.names.insert(
                    function.name.as_str(),
                    Shape::Function(Function::Definition(function)),
                );
            }
            Stmt::ClassDef(_)
            | Stmt::Delete(_)
            | Stmt::TypeAlias(_)
            | Stmt::If(_)
            | Stmt::Match(_)
            | Stmt::Raise(_)
            | Stmt::Try(_)
            | Stmt::Assert(_)
            | Stmt::Import(_)
            | Stmt::ImportFrom(_)
            | Stmt::Global(_)
            | Stmt::Nonlocal(_)
            | Stmt::Expr(_)
            | Stmt::Pass(_)
            | Stmt::Break(_)
            | Stmt::Continue(_)
            | Stmt::IpyEscapeCommand(_) => walk_stmt(self, statement),
        }
    }

    fn go_through(&mut self, repeated: &'a StmtFor) {
        let rows = self.evaluate(&repeated.iter);
        // If the loop only does something under a condition, a lookup could check that.
        let condition = match repeated.body.as_slice() {
            [Stmt::If(only)] if only.elif_else_clauses.is_empty() => Some(&*only.test),
            _ => None,
        };
        let lookup = self.suggest(&rows, &repeated.target, condition.into_iter());
        let (row, size) = self.go_on(rows, self.source.line(&*repeated.iter), lookup);
        self.bind(&repeated.target, row);
        self.repeat(size, |this| this.visit_body(&repeated.body));
        self.visit_body(&repeated.orelse);
    }

    pub(super) fn evaluate(&mut self, expression: &'a Expr) -> Shape<'a> {
        let Some(patience) = self.patience.checked_sub(1) else {
            return Shape::Unknown;
        };
        self.patience = patience;
        match expression {
            Expr::Name(name) => self.name(name.id.as_str(), self.source.line(name)),
            Expr::Attribute(attribute) => {
                let value = self.evaluate(&attribute.value);
                let line = self.source.line(&attribute.attr);
                self.attribute(&value, attribute.attr.as_str(), line)
            }
            Expr::Call(call) => self.call(call),
            Expr::StringLiteral(text) => {
                let text = text.value.to_str().replace(DOLLAR, "$");
                self.analysis.texts.insert(text);
                Shape::Unknown
            }
            Expr::BoolOp(operation) => {
                let values = operation.values.iter();
                join(values.map(|value| self.evaluate(value)).collect())
            }
            Expr::If(choice) => {
                self.evaluate(&choice.test);
                let values = [&choice.body, &choice.orelse];
                join(values.map(|value| self.evaluate(value)).into())
            }
            Expr::Named(named) => {
                let value = self.evaluate(&named.value);
                self.bind(&named.target, value.clone());
                value
            }
            Expr::Lambda(lambda) => Shape::Function(Function::Lambda(lambda)),
            Expr::ListComp(list) => {
                self.comprehend(&list.generators, |this| this.evaluate(&list.elt))
            }
            Expr::SetComp(set) => self.comprehend(&set.generators, |this| this.evaluate(&set.elt)),
            Expr::Generator(generator) => {
                self.comprehend(&generator.generators, |this| this.evaluate(&generator.elt))
            }
            Expr::DictComp(dict) => self.comprehend(&dict.generators, |this| {
                if let Some(key) = &dict.key {
                    this.evaluate(key);
                }
                this.evaluate(&dict.value);
                Shape::Unknown
            }),
            Expr::List(list) => self.list(&list.elts),
            Expr::Set(set) => self.list(&set.elts),
            Expr::Tuple(tuple) => {
                let values = tuple.elts.iter();
                Shape::Tuple(values.map(|value| self.evaluate(value)).collect())
            }
            Expr::Subscript(subscript) => self.subscript(subscript),
            Expr::BinOp(operation) => {
                let left = self.evaluate(&operation.left);
                let right = self.evaluate(&operation.right);
                match (left, right) {
                    // Such as `list(…) + list(…)`.
                    (Shape::List(entry, size), Shape::List(_, more)) => {
                        Shape::List(entry, size + more)
                    }
                    _ => Shape::Unknown,
                }
            }
            Expr::UnaryOp(_)
            | Expr::Dict(_)
            | Expr::Await(_)
            | Expr::Yield(_)
            | Expr::YieldFrom(_)
            | Expr::Compare(_)
            | Expr::FString(_)
            | Expr::TString(_)
            | Expr::BytesLiteral(_)
            | Expr::NumberLiteral(_)
            | Expr::BooleanLiteral(_)
            | Expr::NoneLiteral(_)
            | Expr::EllipsisLiteral(_)
            | Expr::Starred(_)
            | Expr::Slice(_)
            | Expr::IpyEscapeCommand(_) => {
                walk_expr(self, expression);
                Shape::Unknown
            }
        }
    }

    fn name(&mut self, name: &'a str, line: u32) -> Shape<'a> {
        if let Some(column) = name
            .strip_prefix(DOLLAR)
            .filter(|column| !column.is_empty())
        {
            return self.attribute(&Shape::Record(self.table, Reach::Row), column, line);
        }
        if let Some(shape) = self.names.get(name) {
            return shape.clone();
        }
        match name {
            "rec" => return Shape::Record(self.table, Reach::Row),
            "table" => return Shape::Table(self.table),
            _ => {}
        }
        if let Some(table) = self.document.table(name) {
            return Shape::Table(table);
        }
        // Grist's own tables exist too, but are not part of the document here.
        let is_internal = name.starts_with("_grist_");
        if !is_internal && !is_known(name) && !self.defined.includes(name) {
            self.fault(Fault::UnknownName {
                line,
                name: name.to_owned(),
            });
        }
        Shape::Unknown
    }

    /// Reads something like `value[0]` or `value[1:]`.
    fn subscript(&mut self, subscript: &'a ExprSubscript) -> Shape<'a> {
        let value = self.evaluate(&subscript.value);
        self.evaluate(&subscript.slice);
        match value {
            Shape::Records(..) | Shape::List(..) if subscript.slice.is_slice_expr() => value,
            Shape::Records(table, reach, _) => Shape::Record(table, reach),
            Shape::List(entry, _) => *entry,
            Shape::Tuple(values) => join(values),
            Shape::Unknown
            | Shape::Table(_)
            | Shape::Record(..)
            | Shape::Lookup { .. }
            | Shape::Finder(..)
            | Shape::Method(_)
            | Shape::Function(_) => Shape::Unknown,
        }
    }

    fn list(&mut self, values: &'a [Expr]) -> Shape<'a> {
        let size = count(values.len());
        let values = values.iter().map(|value| self.evaluate(value)).collect();
        Shape::List(Box::new(join(values)), size)
    }

    /// Reads something like `value.name`.
    fn attribute(&mut self, value: &Shape<'a>, name: &'a str, line: u32) -> Shape<'a> {
        match *value {
            Shape::Record(table, reach) => {
                self.charge(cost::READ);
                self.read(table, name, reach, line)
                    .map_or(Shape::Unknown, |column| self.value_of(column, reach, None))
            }
            Shape::Records(table, reach, size) => match name {
                "find" | "_find" => Shape::Finder(table, reach),
                "get_one" => Shape::Method(Box::new(Shape::Record(table, reach))),
                _ => {
                    self.charge(cost::READ_MANY * size);
                    if reach == Reach::Table {
                        self.go_through_table(table, line, None);
                    }
                    self.read(table, name, reach, line)
                        .map_or(Shape::Unknown, |column| {
                            self.value_of(column, reach, Some(size))
                        })
                }
            },
            Shape::Table(table) => match name {
                "all" => {
                    self.charge(cost::LOOKUP);
                    Shape::Records(table, Reach::Table, f64::from(table.rows))
                }
                "lookupRecords" => Shape::Lookup {
                    table,
                    is_one: false,
                },
                "lookupOne" => Shape::Lookup {
                    table,
                    is_one: true,
                },
                "Record" | "RecordSet" | "lookupOrAddDerived" | "getSummarySourceGroup" => {
                    Shape::Unknown
                }
                _ if name.starts_with('_') => Shape::Unknown,
                _ => {
                    let table_name = table.name.clone();
                    let column = name.to_owned();
                    self.fault(if table.column(name).is_some() {
                        Fault::NoRows {
                            line,
                            table: table_name,
                            column,
                        }
                    } else {
                        Fault::UnknownColumn {
                            line,
                            table: table_name,
                            column,
                        }
                    });
                    Shape::Unknown
                }
            },
            Shape::Finder(..) if name == "rank" => Shape::Unknown,
            Shape::Finder(table, reach) => Shape::Method(Box::new(Shape::Record(table, reach))),
            Shape::Unknown
            | Shape::List(..)
            | Shape::Tuple(_)
            | Shape::Lookup { .. }
            | Shape::Method(_)
            | Shape::Function(_) => Shape::Unknown,
        }
    }

    /// Notes that the formula reads a column, if there is one.
    pub(super) fn read(
        &mut self,
        table: &'a Table,
        name: &str,
        reach: Reach,
        line: u32,
    ) -> Option<&'a Column> {
        // Every row has these, and Grist's own columns are not part of the document here.
        if name == "id" || name == "manualSort" || name.starts_with(['_', '#']) {
            return None;
        }
        let Some(column) = table.column(name) else {
            if !name.starts_with("gristHelper_") {
                self.fault(Fault::UnknownColumn {
                    line,
                    table: table.name.clone(),
                    column: name.to_owned(),
                });
            }
            return None;
        };
        if reach != Reach::Row && table.name == self.table.name && name == self.column {
            self.charge(cost::WAIT);
            self.slow(Slow::Waits { line });
        }
        let reads = &mut self.analysis.reads;
        let known = reads.entry(table.name_of(column)).or_insert((reach, line));
        if reach > known.0 {
            *known = (reach, line);
        }
        Some(column)
    }

    /// What is in a column, for one row or for many.
    fn value_of(&mut self, column: &'a Column, reach: Reach, rows: Option<f64>) -> Shape<'a> {
        let entries = |table: &Table| {
            f64::from(column.cells.entries) / f64::from(table.rows.max(1)) * rows.unwrap_or(1.0)
        };
        let in_other = reach.max(Reach::Reference);
        match (&column.kind, rows) {
            (Kind::Reference { table }, None) => {
                self.charge(cost::REFERENCE);
                self.document
                    .table(table)
                    .map_or(Shape::Unknown, |table| Shape::Record(table, in_other))
            }
            (Kind::Reference { table }, Some(rows)) => {
                self.document.table(table).map_or(Shape::Unknown, |table| {
                    Shape::Records(table, in_other, rows)
                })
            }
            (Kind::ReferenceList { table }, _) => {
                self.charge(cost::REFERENCE);
                self.document.table(table).map_or(Shape::Unknown, |other| {
                    Shape::Records(other, in_other, entries(other))
                })
            }
            (_, Some(rows)) => Shape::List(Box::new(Shape::Unknown), rows),
            (_, None) => Shape::Unknown,
        }
    }

    /// Goes to each row or entry of something, and says what one is and how many there are.
    pub(super) fn go_on(
        &mut self,
        value: Shape<'a>,
        line: u32,
        lookup: Option<String>,
    ) -> (Shape<'a>, f64) {
        let (entry, size) = match value {
            Shape::Records(table, reach, size) => {
                if reach == Reach::Table {
                    self.go_through_table(table, line, lookup);
                }
                (Shape::Record(table, reach), size)
            }
            Shape::List(entry, size) => (*entry, size),
            Shape::Tuple(values) => {
                let size = count(values.len());
                (join(values), size)
            }
            Shape::Unknown
            | Shape::Table(_)
            | Shape::Record(..)
            | Shape::Lookup { .. }
            | Shape::Finder(..)
            | Shape::Method(_)
            | Shape::Function(_) => (Shape::Unknown, SOME),
        };
        self.charge(cost::STEP * size);
        (entry, size)
    }

    fn go_through_table(&mut self, table: &Table, line: u32, lookup: Option<String>) {
        let is_same = |slow: &Slow| {
            matches!(slow, Slow::WholeTable { line: other, table: name, .. }
                if *other == line && *name == table.name)
        };
        if lookup.is_none() && self.analysis.slow.iter().any(is_same) {
            return;
        }
        self.slow(Slow::WholeTable {
            line,
            table: table.name.clone(),
            rows: table.rows,
            lookup,
        });
    }

    /// Finds a lookup for the rows of a table that pass these conditions.
    fn suggest(
        &self,
        rows: &Shape<'a>,
        target: &Expr,
        conditions: impl Iterator<Item = &'a Expr>,
    ) -> Option<String> {
        let (Shape::Records(table, Reach::Table, _), Expr::Name(row)) = (rows, target) else {
            return None;
        };
        let is_row = |expression: &Expr| {
            expression
                .as_name_expr()
                .is_some_and(|name| name.id == row.id)
        };
        let keys: Vec<_> = conditions
            .flat_map(every_condition)
            .filter_map(|condition| {
                let comparison = condition.as_compare_expr()?;
                let ([CmpOp::Eq], [left, right]) = (&*comparison.ops, &*comparison.operands) else {
                    return None;
                };
                [(left, right), (right, left)]
                    .into_iter()
                    .find_map(|(column, value)| {
                        let attribute = column.as_attribute_expr()?;
                        let column = table.column(attribute.attr.as_str())?;
                        (is_row(&attribute.value) && !any_over_expr(value, &is_row))
                            .then(|| format!("{}={}", column.name, self.source.text(value.range())))
                    })
            })
            .collect();
        (!keys.is_empty()).then(|| format!("{}.lookupRecords({})", table.name, keys.join(", ")))
    }

    fn comprehend(
        &mut self,
        generators: &'a [Comprehension],
        entry: impl FnOnce(&mut Self) -> Shape<'a>,
    ) -> Shape<'a> {
        let names = self.names.clone();
        let before = (self.times, self.is_in_loop);
        let mut total = 1.0;
        for generator in generators {
            let rows = self.evaluate(&generator.iter);
            let lookup = self.suggest(&rows, &generator.target, generator.ifs.iter());
            let (row, size) = self.go_on(rows, self.source.line(&generator.iter), lookup);
            self.bind(&generator.target, row);
            self.times *= size;
            self.is_in_loop = true;
            total *= size;
            for condition in &generator.ifs {
                self.evaluate(condition);
            }
        }
        let entry = entry(self);
        (self.times, self.is_in_loop) = before;
        self.names = names;
        Shape::List(Box::new(entry), total)
    }

    /// Gives a value a name, or several their names.
    pub(super) fn bind(&mut self, target: &'a Expr, value: Shape<'a>) {
        if let Expr::Name(name) = target {
            if name.id.starts_with(DOLLAR) || name.id == "rec" {
                let line = self.source.line(name);
                self.fault(Fault::Assigns { line });
            } else {
                self.names.insert(name.id.as_str(), value);
            }
        } else if let Expr::Tuple(tuple) = target {
            self.bind_each(&tuple.elts, value);
        } else if let Expr::List(list) = target {
            self.bind_each(&list.elts, value);
        } else if let Expr::Starred(rest) = target {
            self.bind(&rest.value, Shape::Unknown);
        } else if let Expr::Attribute(attribute) = target {
            if let Shape::Record(..) = self.evaluate(&attribute.value) {
                let line = self.source.line(attribute);
                self.fault(Fault::Assigns { line });
            }
        } else {
            walk_expr(self, target);
        }
    }

    fn bind_each(&mut self, targets: &'a [Expr], value: Shape<'a>) {
        let mut values = if let Shape::Tuple(values) = value {
            values
        } else {
            Vec::new()
        };
        if values.len() != targets.len() {
            values = vec![Shape::Unknown; targets.len()];
        }
        for (target, value) in targets.iter().zip(values) {
            self.bind(target, value);
        }
    }
}

/// Splits `a and b` into its parts.
fn every_condition(condition: &Expr) -> slice::Iter<'_, Expr> {
    match condition.as_bool_op_expr() {
        Some(both) if both.op == BoolOp::And => both.values.iter(),
        Some(_) | None => slice::from_ref(condition).iter(),
    }
}

pub(super) fn count(number: usize) -> f64 {
    u32::try_from(number).map_or(f64::INFINITY, f64::from)
}
