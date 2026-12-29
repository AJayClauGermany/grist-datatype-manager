# comparison Specification

## Purpose

Shows how a document differs from another one, such as its template, and keeps the choices and colours of both consistent.

## Requirements

### Requirement: Compare two documents

The app SHALL compare the open document with another one, by the names of tables and columns. It SHALL list tables and columns that only one of them has, and for the others differences in type, formula, label, choices and colours.

#### Scenario: A template

- **WHEN** Status offers Blocked in "template.grist", but not in the open "studio.grist"
- **THEN** it lists Blocked as missing here

#### Scenario: Nothing differs

- **WHEN** someone compares a document with a copy of itself
- **THEN** it says that both are the same

### Requirement: Compare two tables

The app SHALL also compare a table with one that has another name, in the same document or in another one.

#### Scenario: A duplicated table

- **WHEN** someone compares Tasks with Tasks_2025 of the same document, which has no column Day
- **THEN** it lists Day as only in Tasks

### Requirement: Take over choices and colours

Someone SHALL be able to take over the missing choices and the different colours of a column from the other document. The other document never changes. Choices that only the open document has stay.

#### Scenario: From a template

- **WHEN** someone takes over Status, where the template also offers Blocked and shows Done in green
- **THEN** the open document offers Blocked in the colours of the template, shows Done in green, and still offers Paused
