//! Reads and saves documents that Grist made, see `fixtures/README.md`.

#[cfg(test)]
mod tests {
    use std::{
        collections::BTreeMap,
        fs,
        path::{Path, PathBuf},
    };

    use app_core::{
        Change, ChangeError, Colors, Column, ColumnName, Document, Kind, Pattern, Role, Runs,
    };
    use app_grist::{OpenError, SaveError, read, save};
    use rusqlite::{Connection, config::DbConfig, types::Value};
    use tempfile::TempDir;

    const STUDIO: &str = "tests/fixtures/studio.grist";

    fn studio() -> Document {
        read(Path::new(STUDIO)).unwrap()
    }

    /// A copy that a test may change.
    fn copy() -> (TempDir, PathBuf) {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("studio.grist");
        fs::copy(STUDIO, &path).unwrap();
        (folder, path)
    }

    fn name(name: &str) -> ColumnName {
        let (table, column) = name.split_once('.').unwrap();
        ColumnName {
            table: table.to_owned(),
            column: column.to_owned(),
        }
    }

    fn column(column: &str) -> Column {
        studio().column(&name(column)).unwrap().clone()
    }

    fn texts(column: &Column) -> Vec<(&str, u32)> {
        let texts = column.cells.texts.iter();
        texts.map(|text| (text.text.as_str(), text.rows)).collect()
    }

    #[test]
    fn reads_tables_and_types() {
        let document = studio();
        assert_eq!(document.name, "studio");
        let tables: Vec<_> = document
            .tables
            .iter()
            .map(|table| (table.name.as_str(), table.rows, table.summarizes.as_deref()))
            .collect();
        assert_eq!(
            tables,
            [
                ("People", 3, None),
                ("Projects", 5, None),
                ("Tasks", 40, None),
                ("Tasks_summary_Assignee", 5, Some("Tasks")),
            ]
        );
        let kind = |table: &str| Kind::Reference {
            table: table.to_owned(),
        };
        assert_eq!(column("Tasks.Project").kind, kind("Projects"));
        assert_eq!(
            column("Tasks_summary_Assignee.Assignee").copies,
            Some(name("Tasks.Assignee"))
        );
        // Grist's own columns are of no interest to people.
        let names: Vec<_> = document.tables[0]
            .columns
            .iter()
            .map(|column| column.name.as_str())
            .collect();
        assert_eq!(names, ["Name", "Role", "Rate", "Hours", "Cost"]);
    }

    #[test]
    fn reads_formulas() {
        let cost = column("Tasks.Cost");
        assert_eq!(cost.formula.unwrap().runs, Runs::Always);
        assert_eq!(cost.cells.errors, 40);
        let created_by = column("Tasks.Created_By").formula.unwrap();
        assert_eq!(
            (created_by.runs, created_by.code.as_str()),
            (Runs::OnTrigger, "user.Name")
        );
        let style = column("Projects.gristHelper_ConditionalRule");
        assert_eq!(
            (style.role, style.label.as_str()),
            (Role::Style, "Style of Due")
        );
        assert_eq!(column("Projects.Title").formula, None);
    }

    #[test]
    fn counts_cells() {
        assert_eq!(column("Tasks.Hours").cells.misfits, 1);
        assert_eq!(texts(&column("Projects.Owner")), [("Margaret", 1)]);
        assert_eq!(
            column("Projects.Year").cells.pattern,
            Some(Pattern::Numbers)
        );
        assert_eq!(column("Tasks.Day").cells.pattern, Some(Pattern::Dates));
        assert_eq!(column("Projects.Notes").cells.empty, 5);
        let contributors = column("Projects.Contributors");
        let names: Vec<_> = texts(&contributors)
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        assert_eq!(names, ["Ada", "Dennis", "Grace", "Linus", "Margaret"]);
    }

    #[test]
    fn reads_pages_with_choices_of_their_own() {
        let status = column("Projects.Status");
        let [page] = status.pages.as_slice() else {
            panic!("one page has its own settings");
        };
        assert_eq!(page.title, "Projects");
        assert!(status.options.contains("Archived") && !page.options.contains("Archived"));
    }

    #[test]
    fn says_why_it_cannot_open_a_file() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("notes.grist");
        assert_eq!(read(&path), Err(OpenError::Missing));
        assert_eq!(read(folder.path()), Err(OpenError::Missing));
        for content in ["", "Remember the milk. ".repeat(100).as_str()] {
            fs::write(&path, content).unwrap();
            assert_eq!(read(&path), Err(OpenError::NotGrist));
        }

        let (_folder, path) = copy();
        let run = |sql: &str| Connection::open(&path).unwrap().execute(sql, []).unwrap();
        run("UPDATE _grist_DocInfo SET schemaVersion = 31");
        assert_eq!(read(&path), Err(OpenError::TooOld));
        run("UPDATE _grist_DocInfo SET schemaVersion = 99");
        assert!(read(&path).is_ok());
        run("ALTER TABLE _grist_Tables_column RENAME COLUMN widgetOptions TO moved");
        assert!(matches!(read(&path), Err(OpenError::Unreadable { .. })));
    }

    /// Everything in a file, by table. The first column of these tables is always the id.
    fn everything(path: &Path) -> BTreeMap<String, Vec<Vec<Value>>> {
        let connection = Connection::open(path).unwrap();
        let mut schema = connection
            .prepare("SELECT name, sql FROM sqlite_schema WHERE type = 'table'")
            .unwrap();
        let tables: Vec<(String, String)> = schema
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        tables
            .into_iter()
            .map(|(name, sql)| {
                let mut all = connection
                    .prepare(&format!("SELECT * FROM \"{name}\""))
                    .unwrap();
                let width = all.column_count();
                let rows = all
                    .query_map([], |row| (0..width).map(|index| row.get(index)).collect())
                    .unwrap()
                    .map(Result::unwrap);
                let rows = std::iter::once(vec![Value::Text(sql)])
                    .chain(rows)
                    .collect();
                (name, rows)
            })
            .collect()
    }

    /// The table, id, old and new value of everything that is different.
    fn differences(before: &Path, after: &Path) -> Vec<(String, i64, String, String)> {
        let (before, after) = (everything(before), everything(after));
        assert!(before.keys().eq(after.keys()));
        let mut differences = Vec::new();
        for (table, rows) in &before {
            assert_eq!(rows.len(), after[table].len());
            for (row, other) in rows.iter().zip(&after[table]) {
                for (value, other) in row.iter().zip(other) {
                    if value != other {
                        let (Value::Integer(id), Value::Text(value), Value::Text(other)) =
                            (&row[0], value, other)
                        else {
                            panic!("{table} has something else than text that is different");
                        };
                        differences.push((table.clone(), *id, value.clone(), other.clone()));
                    }
                }
            }
        }
        differences
    }

    fn files(folder: &TempDir) -> Vec<String> {
        let entries = fs::read_dir(folder.path()).unwrap();
        let mut names: Vec<_> = entries
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    fn add_margaret() -> Change {
        Change::Add {
            column: name("Tasks.Assignee"),
            choice: "Margaret".to_owned(),
            colors: Colors::default(),
        }
    }

    fn remove(choice: &str) -> Change {
        Change::Remove {
            column: name("Projects.Status"),
            choice: choice.to_owned(),
        }
    }

    #[test]
    fn saves_choices_and_changes_nothing_else() {
        let (folder, path) = copy();

        let saved = save(&path, &[add_margaret(), remove("Paused")]).unwrap();

        assert_eq!(files(&folder), [saved.backup.as_str(), "studio.grist"]);
        assert!(saved.backup.starts_with("studio (backup 20"));
        let backup = folder.path().join(&saved.backup);
        assert_eq!(differences(Path::new(STUDIO), &backup), []);

        let changed: Vec<_> = differences(&backup, &path)
            .into_iter()
            .map(|(table, id, before, after)| {
                let is_added = after.contains("Margaret") && !before.contains("Margaret");
                let is_removed = before.contains("Paused") && !after.contains("Paused");
                (table, id, is_added, is_removed)
            })
            .collect();
        let columns = || "_grist_Tables_column".to_owned();
        assert_eq!(
            changed,
            [
                (columns(), 13, false, true),
                (columns(), 24, true, false),
                // The summary table by Assignee.
                (columns(), 35, true, false),
            ]
        );
    }

    #[test]
    fn saves_nothing_if_one_change_is_not_possible() {
        let (folder, path) = copy();
        let connection = Connection::open(&path).unwrap();
        connection
            .execute("UPDATE Projects SET Status = 'Paused' WHERE id = 1", [])
            .unwrap();
        connection.close().unwrap();
        let before = fs::read(&path).unwrap();

        let result = save(&path, &[add_margaret(), remove("Paused")]);

        let reason = ChangeError::InUse {
            column: name("Projects.Status"),
            choice: "Paused".to_owned(),
            rows: 1,
        };
        assert_eq!(result, Err(SaveError::Refused { reason }));
        assert_eq!(fs::read(&path).unwrap(), before);
        assert_eq!(files(&folder), ["studio.grist"]);
    }

    #[test]
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    fn saves_nothing_while_another_program_has_the_document_open() {
        use std::process::{Command, Stdio};

        let (folder, path) = copy();
        let mut other = Command::new("sleep")
            .arg("60")
            .stdin(Stdio::from(fs::File::open(&path).unwrap()))
            .spawn()
            .unwrap();
        let result = save(&path, &[add_margaret()]);
        other.kill().unwrap();
        other.wait().unwrap();

        assert_eq!(result, Err(SaveError::OpenElsewhere));
        assert_eq!(files(&folder), ["studio.grist"]);
        assert!(save(&path, &[add_margaret()]).is_ok());
    }

    /// Windows says that a file is in use even if we use it ourselves, so this needs no other program.
    #[test]
    #[cfg(windows)]
    fn saves_nothing_while_the_document_is_open() {
        let (folder, path) = copy();
        let other = Connection::open(&path).unwrap();
        assert_eq!(
            save(&path, &[add_margaret()]),
            Err(SaveError::OpenElsewhere)
        );
        other.close().unwrap();
        assert_eq!(files(&folder), ["studio.grist"]);
        assert!(save(&path, &[add_margaret()]).is_ok());
    }

    #[test]
    fn copies_what_is_not_in_the_file_yet() {
        let (folder, path) = copy();
        let connection = Connection::open(&path).unwrap();
        connection
            .pragma_update(None, "journal_mode", "wal")
            .unwrap();
        connection
            .execute("UPDATE Projects SET Title = 'New' WHERE id = 1", [])
            .unwrap();
        // Leaves the change in the file next to it, as a crash would.
        connection
            .set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)
            .unwrap();
        connection.close().unwrap();
        assert!(files(&folder).contains(&"studio.grist-wal".to_owned()));

        let backup = save(&path, &[add_margaret()]).unwrap().backup;
        let backup = Connection::open(folder.path().join(backup)).unwrap();
        let title: String = backup
            .query_row("SELECT Title FROM Projects WHERE id = 1", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(title, "New");
    }
}
