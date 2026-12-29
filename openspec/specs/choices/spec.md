# choices Specification

## Purpose

Keeps the choices of each column in step with what the rows contain: which values are missing, which choices nobody uses, and which colours they have.

## Requirements

### Requirement: Find values that are missing from the choices

The app SHALL list each value that a column with choices contains, but does not offer, with the number of rows that have it. This includes each part of a list of choices. A page with separate settings has choices of its own, which count as well.

#### Scenario: A new contributor

- **WHEN** Contributors offers Ada, Grace and Linus, and one row contains Grace and Dennis
- **THEN** it lists "Dennis" as missing, in 1 row

#### Scenario: Missing on one page only

- **WHEN** Status offers Archived, but a page with separate settings does not, and one row is Archived
- **THEN** it lists "Archived" as missing, and names that page

### Requirement: Approve or ignore a missing value

Someone SHALL be able to add a missing value to the choices, or to ignore it. The app SHALL remember what was ignored in a document, and offer to show it again.

#### Scenario: Approve

- **WHEN** someone adds "Margaret" to Assignee
- **THEN** it becomes the last choice, also in the summary tables and pages that have a copy of the list

#### Scenario: Ignore

- **WHEN** someone ignores "Dennis" in Contributors, and opens the document again
- **THEN** it does not count as missing, and is listed as ignored

### Requirement: Find choices without a use

The app SHALL mark each choice that no row contains, and offer to remove it. If a formula contains it as text, the app SHALL name the column of that formula. A choice that is in use cannot be removed.

#### Scenario: Nobody uses it

- **WHEN** Status offers Paused, and no row has it
- **THEN** it can be removed

#### Scenario: A formula mentions it

- **WHEN** no row is Archived, but the formula of Late contains "Archived"
- **THEN** it says that Late mentions it

#### Scenario: Used by the time of saving

- **WHEN** someone removes "Paused", and a row in the file has it by the time they save
- **THEN** nothing is saved, and the app says that Paused is in use

### Requirement: Show and change colours

The app SHALL show each choice in its colours, as Grist does, and let people change the background and the text, or return to the standard colours.

#### Scenario: A new background

- **WHEN** someone gives Active in Status the background #FFD5B5
- **THEN** it is shown with it at once, and Grist shows the same after saving
