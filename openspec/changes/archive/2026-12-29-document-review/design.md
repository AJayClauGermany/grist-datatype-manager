# Design

## Approach

A `.grist` file is a SQLite database. Grist keeps its own lists of tables and columns next to the rows. The choices and colours of a column are JSON in one field, `_grist_Tables_column.widgetOptions`. A page with separate settings has a copy in `_grist_Views_section_field.widgetOptions`, and so has each summary table that groups by the column. Results of formulas are stored too, errors included, so nothing has to run to find them.

- **`crates/core`** knows what a document consists of: tables, columns, options, and for each column how many cells are empty, wrong or failed. It counts cells as they are read, and keeps none, except for texts in columns with choices or references. On this it builds four functions from values to values: apply changes, review, compare, and read a formula.
- **`crates/grist`**, which is new, opens the file with SQLite, and saves. It has no rules of its own.
- **Formulas** are parsed with Ruff's Python parser, after replacing `$` like Grist does. The core then follows which table each expression is about, how often each loop runs, and adds up what that costs. The costs were measured with Grist's own engine.
- **Saving** repeats the approved changes on what is in the file at that moment, instead of writing back what was shown. A choice that is in use by then is not removed.
- **The interface** keeps the document as it was opened and a list of changes. After each click, it asks the core what the document would look like. So what is shown before saving is what is saved.
- **In a browser**, during development and tests, two sample documents take the place of files. They were made by Grist and read by `crates/grist`.

## Tried

- **Does Grist accept a file that was edited elsewhere?** Made a document with a real Grist server, added a choice with SQLite, and let Grist load it. Every row, table, page and other setting was the same, and Grist went on working with it. A direct edit of the file is enough, without a running Grist.
- **Can nothing else be written?** SQLite asks a function before it does anything. With one that only allows an update of `widgetOptions`, changing a row, a type, and deleting or adding anything failed with "not authorized". The guarantee comes from SQLite, not from our care.
- **What if Grist has the document open?** Changed the file meanwhile. Grist did not notice, and its next change to that column removed ours. So saving refuses while another program has the file open. Linux lists open files in `/proc`, and on macOS `lsof` does.
- **What makes a formula slow?** Timed 19 formulas with Grist's engine and its timer. One cell costs about 3 µs, each row of another table that is visited 1 to 2 µs, a lookup 10 µs, `DATEVALUE` 45 µs, `RECORD` 35 µs or more, and `PREVIOUS` 190 µs. A formula that goes through 4,000 rows for each of 1,000 rows took 8 s, and 0.03 s with a lookup. Reading dates with `strptime` and regular expressions cost next to nothing, so the app does not warn about them, as was planned.
- **Are the estimates any good?** Timed 19 formulas again, for 1,000 People and 4,000 Tasks, adjusted the costs to them, and compared both. All but one estimate were off by less than 2.2 times, though other formulas may do worse. Every formula that took over a second was estimated as heavy, and none of the others was.

  | Formula in short                                  | Measured | Estimated |
  | ------------------------------------------------- | -------- | --------- |
  | `$Hours * 2`                                      | 9 ms     | 10 ms     |
  | A value through a reference                       | 21 ms    | 17 ms     |
  | `lookupOne`                                       | 65 ms    | 53 ms     |
  | `SUM` of a lookup                                 | 29 ms    | 20 ms     |
  | A lookup inside of a loop                         | 366 ms   | 463 ms    |
  | `PREVIOUS`                                        | 763 ms   | 733 ms    |
  | `DATEVALUE`                                       | 187 ms   | 191 ms    |
  | `strptime`                                        | 43 ms    | 11 ms     |
  | A loop through `Tasks.all`, for each person       | 3,257 ms | 4,048 ms  |
  | The same, but it stops at the first row that fits | 4,181 ms | 8,848 ms  |
  | Every pair of tasks                               | 8,018 ms | 8,812 ms  |

- **Does it read formulas that others wrote?** Read the 299 formulas in the 115 documents that Grist tests itself with. It wrongly complained about formulas that use Grist's own tables, such as `_grist_Tables`, which is fixed. What it missed only fails while running, such as `1/0`.
- **Does Grist accept what the app saved?** Added, removed and painted choices with the app, and loaded the file with a real Grist server. Of 2,397 cells, including Grist's own tables, four differed: the choices of both columns, of the summary table, and of the page with separate settings. Grist went on working with the document. While it had the document open, the app refused to save.
- **Can formulas be parsed in a browser too?** Ruff's parser compiles to WebAssembly, and reads what Grist accepts once `$` is replaced.

## Decisions

- **Write to the file, not through Grist's API.** Grist Desktop picks a random port and refuses other programs by default. The file is always there, and the documents are meant to be put in order before opening them. The price is that Grist has to be closed, and that its undo does not know our changes. A copy of the file replaces that.
- **Only choices are written**, see [DATA-002](../../../../docs/decisions/DATA-002-only-choices-are-written-to-a-grist-document.md).
- **rusqlite instead of sqlx.** sqlx checks queries against a schema while compiling, but every document has its own tables. rusqlite also offers the function that SQLite asks for permission.
- **Ruff's parser instead of searching the text.** Loops, comments and texts cannot be told apart reliably with patterns. Its version is pinned, because it makes no promises about compatibility.
- **Estimated time instead of a score.** "About 8 s" can be compared with Grist's formula timer. A score cannot.
- **Desktop only.** A browser cannot write to a file in place, so that part of the template was removed.

## Risks

- The estimate is off by several times on another computer, and Grist Desktop runs Python more slowly than the server that was measured. It is meant to rank formulas, and says "about".
- A newer Grist could move choices elsewhere. Tests read a document made by the current version, and an unknown structure is refused rather than guessed.
- On Windows, the app asks to open the file alone, which fails if another program has it. CI compiles this, but nobody has tried it yet. The same goes for `lsof` on macOS, which was only tried on Linux.
- Documents from before 2022, with a schema older than version 32, are refused. Grist updates them when it opens them.

## Open questions

None
