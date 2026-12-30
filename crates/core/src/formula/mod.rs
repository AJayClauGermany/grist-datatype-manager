//! Reads formulas without running them.
//!
//! Follows what each part of a formula is, such as a row of a certain table. This tells which columns
//! it reads and whether they exist, and adds up how long that takes.

mod calls;
mod cost;
mod evaluate;
mod names;
mod shape;
mod source;

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

pub(crate) use cost::whole;

use crate::document::{ColumnName, Document, Table};

/// How a formula gets to a value. Later ones are more work, and change more often.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
pub enum Reach {
    /// It is in the same row.
    Row,
    /// The row refers to the row that it is in.
    Reference,
    /// By looking for rows with certain values.
    Lookup,
    /// By going through all rows of a table.
    Table,
}

/// Why a formula cannot work.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(tag = "_tag")]
pub enum Fault {
    /// It is not Python.
    Syntax {
        /// Where, starting with 1.
        line: u32,
        /// What is wrong.
        message: String,
    },
    /// Its last line has no value, and nothing returns one.
    NoResult {
        /// The last line.
        line: u32,
    },
    /// A table has no such column.
    UnknownColumn {
        /// Where, starting with 1.
        line: u32,
        /// The table.
        table: String,
        /// The column that it does not have.
        column: String,
    },
    /// There is no table, function or variable with this name.
    UnknownName {
        /// Where, starting with 1.
        line: u32,
        /// The name.
        name: String,
    },
    /// It asks a table for a column. Only its rows have values.
    NoRows {
        /// Where, starting with 1.
        line: u32,
        /// The table.
        table: String,
        /// The column.
        column: String,
    },
    /// It assigns to a column, probably instead of comparing.
    Assigns {
        /// Where, starting with 1.
        line: u32,
    },
    /// It needs its own result, through these columns.
    Circular {
        /// The columns from the one that it reads to itself.
        through: Vec<ColumnName>,
    },
    /// It is so long that it was not read.
    TooLong,
}

/// What takes time in a formula.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[cfg_attr(feature = "specta", derive(specta::Type))]
#[cfg_attr(feature = "wasm", derive(tsify::Tsify))]
#[serde(tag = "_tag")]
pub enum Slow {
    /// It goes through a whole table, for each row. Each change there calculates all rows again.
    WholeTable {
        /// Where, starting with 1.
        line: u32,
        /// The table.
        table: String,
        /// How many rows it has.
        rows: u32,
        /// What finds the same rows directly.
        lookup: Option<String>,
    },
    /// It looks something up in a loop.
    LookupInLoop {
        /// Where, starting with 1.
        line: u32,
        /// In which table.
        table: String,
        /// About how often for each row.
        times: u32,
    },
    /// It looks up the same thing again, instead of keeping it in a variable.
    RepeatedLookup {
        /// Where it does so again, starting with 1.
        line: u32,
        /// The lookup.
        lookup: String,
    },
    /// Each row needs the result of another one, so they are calculated one after the other.
    Waits {
        /// Where, starting with 1.
        line: u32,
    },
    /// It depends on the time, so Grist calculates it again and again.
    Clock {
        /// Where, starting with 1.
        line: u32,
    },
    /// It asks a server.
    Network {
        /// Where, starting with 1.
        line: u32,
    },
    /// It reads each column of a row, so it depends on all of them.
    WholeRecord {
        /// Where, starting with 1.
        line: u32,
    },
    /// A function of Grist that is slow compared to others.
    Function {
        /// Where, starting with 1.
        line: u32,
        /// Its name.
        name: String,
    },
}

/// What reading a formula found out.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Analysis {
    /// The columns that it reads, in which way, and in which line.
    pub(crate) reads: BTreeMap<ColumnName, (Reach, u32)>,
    pub(crate) faults: BTreeSet<Fault>,
    pub(crate) slow: BTreeSet<Slow>,
    /// All texts in it.
    pub(crate) texts: BTreeSet<String>,
    /// How long it takes for one row, in microseconds.
    pub(crate) time: f64,
}

/// Reads the formula of a column in this table.
pub(crate) fn analyze(document: &Document, table: &Table, column: &str, code: &str) -> Analysis {
    let fail = |fault| Analysis {
        faults: BTreeSet::from([fault]),
        ..Analysis::default()
    };
    match source::Source::parse(code) {
        Ok(source) => evaluate::evaluate(document, table, column, &source),
        Err(fault) => fail(fault),
    }
}

/// Makes room for formulas that are nested deeply.
pub(crate) fn with_room<T>(work: impl FnOnce() -> T) -> T {
    #[cfg(not(target_family = "wasm"))]
    return stacker::grow(source::ROOM, work);
    #[cfg(target_family = "wasm")]
    work()
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::{
        document::Column,
        testing::{column, document, formula},
    };

    /// People, Projects and Tasks, with this many rows in each.
    fn studio(rows: u32) -> Document {
        let mut names = column("Assignee", "Text", &[]);
        names.cells.distinct = rows / 4;
        let columns = |columns: &[(&str, &str)]| -> Vec<Column> {
            let columns = columns.iter();
            columns
                .map(|(name, kind)| column(name, kind, &[]))
                .collect()
        };
        let mut tasks = columns(&[
            ("Title", "Text"),
            ("Project", "Ref:Projects"),
            ("Hours", "Numeric"),
            ("Day", "Text"),
            ("Done", "Bool"),
        ]);
        tasks.extend([names, formula("Total", "")]);
        let mut document = document(vec![
            ("People", columns(&[("Name", "Text"), ("Rate", "Numeric")])),
            (
                "Projects",
                columns(&[
                    ("Title", "Text"),
                    ("Owner", "Ref:People"),
                    ("Tasks", "RefList:Tasks"),
                ]),
            ),
            ("Tasks", tasks),
        ]);
        for table in &mut document.tables {
            table.rows = rows;
        }
        document
    }

    /// Reads a formula of the column Total in Tasks.
    fn read(code: &str) -> Analysis {
        read_in("Tasks", 1000, code)
    }

    fn read_in(table: &str, rows: u32, code: &str) -> Analysis {
        let document = studio(rows);
        let table = document.table(table).unwrap();
        with_room(|| analyze(&document, table, "Total", code))
    }

    /// The columns that a formula reads, such as "Tasks.Hours".
    fn reads(code: &str) -> Vec<(String, Reach)> {
        let analysis = read(code);
        assert_eq!(faults(&analysis), [], "{code}");
        let reads = analysis.reads.iter();
        reads
            .map(|(column, (reach, _))| (column.to_string(), *reach))
            .collect()
    }

    fn faults(analysis: &Analysis) -> Vec<Fault> {
        analysis.faults.iter().cloned().collect()
    }

    fn slow(code: &str) -> Vec<Slow> {
        read(code).slow.into_iter().collect()
    }

    fn unknown_column(line: u32, table: &str, column: &str) -> Fault {
        Fault::UnknownColumn {
            line,
            table: table.to_owned(),
            column: column.to_owned(),
        }
    }

    /// Seconds for all rows.
    fn seconds(table: &str, rows: u32, code: &str) -> f64 {
        read_in(table, rows, code).time * f64::from(rows) / 1e6
    }

    #[test]
    fn says_what_a_formula_reads() {
        use Reach::{Lookup, Reference, Row, Table};

        let expect = |code: &str, expected: &[(&str, Reach)]| {
            let expected: Vec<_> = expected
                .iter()
                .map(|(column, reach)| ((*column).to_owned(), *reach))
                .collect();
            assert_eq!(reads(code), expected, "{code}");
        };
        expect("$Hours * 2", &[("Tasks.Hours", Row)]);
        expect(
            "rec.Hours if rec.id else $manualSort",
            &[("Tasks.Hours", Row)],
        );
        expect(
            "$Project.Owner.Name",
            &[
                ("People.Name", Reference),
                ("Projects.Owner", Reference),
                ("Tasks.Project", Row),
            ],
        );
        expect(
            "People.lookupOne(Name=$Assignee).Rate",
            &[
                ("People.Name", Lookup),
                ("People.Rate", Lookup),
                ("Tasks.Assignee", Row),
            ],
        );
        expect(
            "SUM(Tasks.lookupRecords(Project=$Project, order_by=('-Day', 'Title')).Hours)",
            &[
                ("Tasks.Day", Lookup),
                ("Tasks.Hours", Lookup),
                ("Tasks.Project", Lookup),
                ("Tasks.Title", Lookup),
            ],
        );
        expect(
            "sum(person.Rate for person in People.all if person.Name == $Assignee)",
            &[
                ("People.Name", Table),
                ("People.Rate", Table),
                ("Tasks.Assignee", Row),
            ],
        );
        expect("table.all.Done", &[("Tasks.Done", Table)]);
        expect(
            "PREVIOUS(rec, order_by='Day').Hours",
            &[("Tasks.Day", Lookup), ("Tasks.Hours", Lookup)],
        );
    }

    #[test]
    fn follows_rows_through_variables_and_functions() {
        // Each of these reads the hours of a row that a lookup found, and nothing it cannot find.
        for code in [
            "tasks = Tasks.lookupRecords(Title='x')\nreturn tasks[0].Hours",
            "for task in Tasks.lookupRecords(Title='x'):\n  return task.Hours",
            "[a.Hours for a, b in zip(Tasks.lookupRecords(Title='x'), [1])]",
            "[task.Hours for i, task in enumerate(Tasks.lookupRecords(Title='x')[1:])]",
            "max(Tasks.lookupRecords(Title='x'), key=lambda task: task.Hours)",
            "sorted(Tasks.lookupRecords(Title='x'), key=lambda t: t.id)[-1].Hours",
            "next((t for t in Tasks.lookupRecords(Title='x')), None).Hours",
            "list(map(lambda t: t.Hours, Tasks.lookupRecords(Title='x')))",
            "list(filter(lambda t: t.Hours, Tasks.lookupRecords(Title='x')))",
            "def hours(task):\n  return task.Hours\nreturn hours(Tasks.lookupOne(Title='x'))",
            "(task := Tasks.lookupOne(Title='x')).Hours",
            "IF(True, Tasks.lookupOne(Title='x'), None).Hours",
            "(Tasks.lookupOne(Title='x') or rec).Hours",
            "Tasks.lookupRecords(Title='x').find.le(3).Hours",
            "VLOOKUP(Tasks, Title='x').Hours",
            "f\"{Tasks.lookupOne(Title='x').Hours} hours\"",
        ] {
            assert_eq!(
                reads(code),
                [
                    ("Tasks.Hours".to_owned(), Reach::Lookup),
                    ("Tasks.Title".to_owned(), Reach::Lookup),
                ],
                "{code}"
            );
        }
    }

    #[test]
    fn finds_names_that_do_not_exist() {
        let found = |code: &str| faults(&read(code));
        assert_eq!(
            found("$Hourz * People.lookupOne(Name=$Assignee).Rate"),
            [unknown_column(1, "Tasks", "Hourz")]
        );
        assert_eq!(
            found("# First\nPeople.lookupOne(Naem=1,\n  order_by='-Age').Ratte"),
            [
                unknown_column(2, "People", "Age"),
                unknown_column(2, "People", "Naem"),
                unknown_column(3, "People", "Ratte"),
            ]
        );
        assert_eq!(
            found("$Project.Nmae"),
            [unknown_column(1, "Projects", "Nmae")]
        );
        let unknown = |name: &str| {
            [Fault::UnknownName {
                line: 1,
                name: name.to_owned(),
            }]
        };
        assert_eq!(found("Persons.lookupOne(Name=1)"), unknown("Persons"));
        assert_eq!(found("SUMM($Hours)"), unknown("SUMM"));
        assert_eq!(
            found("People.Name"),
            [Fault::NoRows {
                line: 1,
                table: "People".to_owned(),
                column: "Name".to_owned(),
            }]
        );
    }

    #[test]
    fn knows_the_names_that_a_formula_defines() {
        for code in [
            "import os.path as p, json\nfrom random import choice as c\n(p, json, c)",
            "from random import *\nshuffle([])",
            "def f(a, *b, c=1, **d):\n  return a, b, c, d\nf(1)",
            "try:\n  1\nexcept ValueError as e:\n  return e\nreturn 1",
            "match $Title:\n  case [a, *b]: return a, b\n  case {'x': 1, **c}: return c\n",
            "with open('x') as f:\n  return f",
            "(lambda x, *y: (x, y))(1)",
            "class A: pass\nA()",
            "_grist_Tables.lookupOne(tableId='Tasks').id",
            "[(a, b) for a, *b in []]",
            "len($Title), re.sub('a', 'b', $Title), math.pi, datetime.date.today(), user.Name, value",
        ] {
            assert_eq!(faults(&read(code)), [], "{code}");
        }
    }

    #[test]
    fn ignores_names_in_texts_and_comments() {
        let code = "'$Hourz' # and $Hourz\n";
        assert_eq!(reads(code), []);
        assert_eq!(read(code).texts, BTreeSet::from(["$Hourz".to_owned()]));
    }

    #[test]
    fn says_what_is_wrong_with_the_syntax() {
        let line = |code: &str| match faults(&read(code)).as_slice() {
            [Fault::Syntax { line, message }] => {
                assert!(!message.contains("DOLLAR"), "{message}");
                *line
            }
            other => panic!("{code}: {other:?}"),
        };
        assert_eq!(line("$Hours +"), 1);
        assert_eq!(line("a = 1\n\nif a\n  return 2"), 3);
        assert_eq!(line("People.lookupOne($Name=1)"), 1);
        // Grist allows a formula to be indented as a whole.
        assert_eq!(reads("  a = 1\n  $Hours").len(), 1);
    }

    #[test]
    fn finds_formulas_without_a_result() {
        assert_eq!(faults(&read("a = 1\nb = 2")), [Fault::NoResult { line: 2 }]);
        assert_eq!(
            faults(&read("if $Done:\n  1\nelse:\n  2")),
            [Fault::NoResult { line: 1 }]
        );
        assert_eq!(faults(&read("if $Done:\n  return 1")), []);
        assert_eq!(faults(&read("# Later")), []);
    }

    #[test]
    fn finds_assignments_to_a_column() {
        for code in [
            "$Hours = 1\nreturn 2",
            "rec.Hours += 1\nreturn 2",
            "rec = 1\nreturn 2",
            "[1 for $Hours in [1]]",
        ] {
            assert_eq!(faults(&read(code)), [Fault::Assigns { line: 1 }], "{code}");
        }
    }

    #[test]
    fn suggests_a_lookup_instead_of_a_loop() {
        let suggested = |code: &str| match read_in("Projects", 1000, code)
            .slow
            .into_iter()
            .collect::<Vec<_>>()
            .as_slice()
        {
            [
                Slow::WholeTable {
                    table,
                    rows,
                    lookup,
                    ..
                },
            ] => {
                assert_eq!((table.as_str(), *rows), ("Tasks", 1000));
                lookup.clone()
            }
            other => panic!("{code}: {other:?}"),
        };
        let expect = |code: &str, lookup: &str| {
            assert_eq!(suggested(code).as_deref(), Some(lookup), "{code}");
        };
        expect(
            "sum(t.Hours for t in Tasks.all if t.Project == rec)",
            "Tasks.lookupRecords(Project=rec)",
        );
        expect(
            "len([t for t in Tasks.all if $Title.lower() == t.Title and not t.Done and t.Day == 'x'])",
            "Tasks.lookupRecords(Title=$Title.lower(), Day='x')",
        );
        expect(
            "n = 0\nfor t in Tasks.lookupRecords():\n  if t.Project == rec:\n    n += 1\nreturn n",
            "Tasks.lookupRecords(Project=rec)",
        );
        assert_eq!(
            suggested("sum(t.Hours for t in Tasks.all if t.Hours > 1)"),
            None
        );
        assert_eq!(
            suggested("sum(t.Hours for t in Tasks.all if t.Day == t.Title)"),
            None
        );
        assert_eq!(suggested("SUM(Tasks.all.Hours)"), None);
    }

    #[test]
    fn explains_what_takes_time() {
        assert_eq!(slow("$Hours / 2"), []);
        assert_eq!(
            slow("sum(People.lookupOne(Name=n).Rate for n in range(20))"),
            [Slow::LookupInLoop {
                line: 1,
                table: "People".to_owned(),
                times: 20,
            }]
        );
        assert_eq!(
            slow(
                "a = People.lookupOne(Name=$Title)\nb = People.lookupOne(Name=$Title).Rate\na.Rate or b"
            ),
            [Slow::RepeatedLookup {
                line: 2,
                lookup: "People.lookupOne(Name=$Title)".to_owned(),
            }]
        );
        assert_eq!(slow("$Day < NOW()"), [Slow::Clock { line: 1 }]);
        assert_eq!(
            slow("\nREQUEST('https://example.com')"),
            [Slow::Network { line: 2 }]
        );
        assert_eq!(slow("RECORD(rec)"), [Slow::WholeRecord { line: 1 }]);
        let function = |name: &str| Slow::Function {
            line: 1,
            name: name.to_owned(),
        };
        assert_eq!(slow("DATEVALUE($Day)"), [function("DATEVALUE")]);
        assert_eq!(
            slow("(PREVIOUS(rec, order_by='Title').Total or 0) + $Hours"),
            [Slow::Waits { line: 1 }, function("PREVIOUS")]
        );
    }

    #[test]
    fn estimates_the_time_that_grist_needs() {
        // Seconds that Grist's engine took, on tables of the same size.
        for (table, rows, code, measured) in [
            ("Tasks", 4000, "$Hours * 2", 0.009),
            ("Tasks", 4000, "$Project.Title", 0.021),
            ("Tasks", 4000, "DATEVALUE($Day)", 0.19),
            ("Tasks", 1000, "sum(p.Rate for p in People.all)", 0.81),
            (
                "Projects",
                1000,
                "sum(t.Hours for t in Tasks.all if t.Project == rec)",
                2.0,
            ),
        ] {
            let ratio = seconds(table, rows, code) / measured;
            assert!((0.5..2.0).contains(&ratio), "{code}: {ratio}");
        }
        assert!(
            seconds(
                "Projects",
                1000,
                "SUM(Tasks.lookupRecords(Assignee=$Title).Hours)"
            ) < 0.1
        );
    }

    #[test]
    fn survives_what_is_nested_deeply() {
        for (open, close) in [
            ("-", ""),
            ("[", "]"),
            ("a.", "a"),
            ("lambda: ", "1"),
            ("1+", "1"),
        ] {
            let times = 40_000 / open.len();
            for close in [close.repeat(times), close.to_owned()] {
                read(&format!("{}1{close}", open.repeat(times)));
            }
        }
        assert_eq!(faults(&read(&"1+".repeat(50_000))), [Fault::TooLong]);
        // Each function calls the one before it twice.
        let functions: Vec<_> = (1..60)
            .map(|n| format!("def f{n}(x): return f{}(x) + f{}(x)\n", n - 1, n - 1))
            .collect();
        let functions = functions.concat();
        read(&format!("def f0(x): return x\n{functions}f59(rec)"));
    }

    /// Pieces of formulas, so that they are often valid.
    fn code() -> impl Strategy<Value = String> {
        let piece = prop::sample::select(vec![
            "$Hours",
            "$Project",
            "$",
            "rec",
            "Tasks",
            ".all",
            ".Total",
            ".lookupOne(",
            "Title=",
            "(",
            ")",
            "[",
            "]",
            "for t in ",
            "if ",
            "else ",
            ": ",
            "\n",
            "  ",
            "return ",
            "=",
            "==",
            "lambda t",
            ", ",
            "+",
            "'",
            "\"\"\"",
            "f'{",
            "}'",
            "1",
            "t",
            "def f(",
            "sum(",
            "max(",
            "RECORD(",
            "order_by=",
            "#",
            "é",
            "\u{0}",
            "\\",
            "match ",
            "case ",
            "*",
            "import ",
        ]);
        prop::collection::vec(piece, 0..25).prop_map(|pieces| pieces.concat())
    }

    proptest! {
        #[test]
        fn reads_any_text(code in prop_oneof![code(), any::<String>()]) {
            let analysis = read(&code);
            prop_assert!(analysis.time >= 0.0);
            // The end of the text may be a line of its own.
            let lines = 1..=code.lines().count().saturating_add(1);
            for fault in analysis.faults {
                if let Fault::Syntax { line, .. } | Fault::UnknownName { line, .. } = fault {
                    prop_assert!(lines.contains(&usize::try_from(line).unwrap()));
                }
            }
        }
    }
}
