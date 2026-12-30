# documents Specification

## Purpose

Opens a Grist document from a file, shows what it consists of without its rows, and saves approved changes without endangering anything else in it.

## Requirements

### Requirement: Show the structure of a document

The app SHALL show each table of an opened document with its number of rows, and each column with its label, its type, and whether a formula fills it. It MUST NOT show rows. It only shows texts that are choices, or that are written where a reference belongs.

#### Scenario: A document with three tables

- **WHEN** someone opens "studio.grist", which has the tables People, Projects and Tasks
- **THEN** it says that Tasks has 40 rows, that Project refers to Projects, and that Cost has a formula

#### Scenario: How tables fit together

- **WHEN** Tasks has a reference to Projects, and a formula in People looks up rows of Tasks
- **THEN** it shows a connection from Tasks to Projects, and one from People to Tasks

### Requirement: Point out cells that do not fit their type

The app SHALL say how many cells of a column do not fit its type, and how many contain an error. For references, it SHALL also list the texts that match no row.

#### Scenario: Text in a column with numbers

- **WHEN** Hours in Tasks has the type Numeric, and one of its cells contains "about 3"
- **THEN** it says that 1 cell of Hours is not a number, without showing the cell

#### Scenario: Someone who is not in the other table

- **WHEN** Owner in Projects refers to People, and one cell contains the text "Margaret", who is not in People
- **THEN** it lists "Margaret" as missing from People

### Requirement: Suggest a better type

The app SHALL suggest another type for a column of text whose cells are all numbers, are all dates, or repeat a few short texts.

#### Scenario: Years written as text

- **WHEN** Year in Projects has the type Text, and all its cells are like "2024"
- **THEN** it suggests a number as type

#### Scenario: Codes with leading zeros

- **WHEN** a column of text contains "00501" and "10001"
- **THEN** it does not suggest a number

### Requirement: Save approved changes together

The app SHALL write all approved changes to the file at once, or none of them, and only after making a copy of the file next to it. It SHALL say what the copy is called.

#### Scenario: Two changes

- **WHEN** someone approved "Margaret" for Assignee and removed "Paused" from Status, and saves "studio.grist"
- **THEN** both are in the file, and the copy without them has a name such as "studio (backup 2026-12-29 14.05.10).grist"

### Requirement: Change nothing but choices

The app MUST NOT change anything in a document but lists of choices and their colours.

#### Scenario: After saving

- **WHEN** someone saves a changed list of choices
- **THEN** every row, type, formula, page and other setting in the file is the same as before

### Requirement: Leave open documents alone

The app SHALL refuse to save while another program has the file open, and say so, because that program would overwrite the changes. The approved changes stay, to be saved later.

#### Scenario: Open in Grist

- **WHEN** someone saves while Grist has the document open
- **THEN** the file stays as it is, and the app says to close it in Grist first

### Requirement: Explain why a file cannot be opened

The app SHALL say why it cannot open a file: it is gone, it is not a Grist document, or its version is too old. The file is never changed by opening it.

#### Scenario: Another kind of file

- **WHEN** someone opens a text file that was renamed to "notes.grist"
- **THEN** it says that this is not a Grist document
