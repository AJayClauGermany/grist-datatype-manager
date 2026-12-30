# Tasks

## 1. Read a document

- [x] 1.1 Describe a document in `crates/core`, and count cells while reading them. Unit tests cover the scenarios "Text in a column with numbers", "Someone who is not in the other table", "Years written as text" and "Codes with leading zeros"
- [x] 1.2 Add `crates/grist`, which reads a file into it. Tests read `studio.grist`, made by Grist, and cover "A document with three tables" and "Another kind of file". `deny.toml` keeps SQLite out of other crates

## 2. Choices

- [x] 2.1 Apply changes to a document in the core. A property test checks that no other option changes, for any options and changes. Unit tests cover "Approve", "Used by the time of saving" and "A new background"
- [x] 2.2 Save in `crates/grist`. Tests with a real file cover "Two changes" and "After saving" by comparing every table before and after, and "Open in Grist" with a second process that has the file open. Another test tries to write something else

## 3. Formulas

- [x] 3.1 Parse formulas and follow what they read. Unit tests cover every scenario of `formulas`. A property test checks that no text makes it crash
- [x] 3.2 Compare the estimates with the times that Grist's engine needs, and write the result in the design

## 4. Review and comparison

- [x] 4.1 Put together what the interface shows, in the core. Unit tests cover the scenarios of `choices` about finding values, and "How tables fit together"
- [x] 4.2 Compare documents and tables in the core. Unit tests cover every scenario of `comparison`
- [x] 4.3 Print the review with the command line. A test runs the program with a real file

## 5. The interface

- [x] 5.1 Add `Documents` to the platform, for the desktop and with sample documents in browsers. The contract covers opening, saving and errors, in both
- [x] 5.2 Show the overview, choices, formulas and comparison. Component tests cover "Approve", "Ignore", "A formula mentions it", "From a template" and "Nothing differs", and a refused save
- [x] 5.3 Open and save a real file in the desktop app. An end-to-end test does so, and compares the file

## 6. Together

- [x] 6.1 Load a saved document with a real Grist server, and compare everything
- [x] 6.2 Say in README.md what the app does and for whom, and update the table of crates in AGENTS.md
