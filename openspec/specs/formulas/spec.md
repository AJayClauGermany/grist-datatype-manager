# formulas Specification

## Purpose

Reads every formula without running it, to tell which ones cannot work, what they depend on, and which ones take a lot of time and why.

## Requirements

### Requirement: Say what a formula reads

The app SHALL list the columns that a formula reads, and how it reaches them: in the same row, through a reference, by a lookup, or by going through a whole table.

#### Scenario: A lookup

- **WHEN** Hours in People is `SUM(Tasks.lookupRecords(Assignee=$Name).Hours)`
- **THEN** it lists Name in the same row, and Assignee and Hours of Tasks by a lookup

### Requirement: Find formulas that cannot work

The app SHALL say in which line a formula has a mistake: its syntax is wrong, it names a table, column or function that does not exist, it has no result, it assigns to a column, or it reads itself. It SHALL also say in how many rows the last result was an error.

#### Scenario: A column that does not exist

- **WHEN** Cost in Tasks is `$Hourz * People.lookupOne(Name=$Assignee).Rate`
- **THEN** it says that Tasks has no column Hourz, in line 1

#### Scenario: Text that looks like a column

- **WHEN** a formula contains the text `"$Hourz"` or a comment with it
- **THEN** it does not say anything about it

### Requirement: Estimate how heavy a formula is

The app SHALL estimate how long it takes to calculate a formula for all rows, from the number of rows and what the formula does with them. It SHALL call it light below 0.1 seconds, moderate below 1 second, and heavy from there, and list the heaviest first.

#### Scenario: Every row of another table, for each row

- **WHEN** Projects has 1,000 rows, Tasks has 4,000, and a formula in Projects is `sum(t.Hours for t in Tasks.all if t.Project == rec)`
- **THEN** it is heavy

#### Scenario: Only its own row

- **WHEN** a table has 1,000 rows, and a formula is `$Hours * $Rate`
- **THEN** it is light

### Requirement: Explain what makes a formula slow

The app SHALL name what takes time in a formula, with its line: going through a whole table, a lookup inside of a loop, the same lookup twice, rows that wait for each other, the time of day, a request to a server, reading a whole row, and Grist's slow functions. Where a lookup could replace a loop, it SHALL show that lookup.

#### Scenario: A loop that a lookup could replace

- **WHEN** a formula in Projects is `sum(t.Hours for t in Tasks.all if t.Project == rec)`
- **THEN** it says that it goes through all rows of Tasks, and suggests `Tasks.lookupRecords(Project=rec)`

#### Scenario: A running total

- **WHEN** Running_Total in Tasks is `(PREVIOUS(rec, order_by="Title").Running_Total or 0) + $Hours`
- **THEN** it says that each row waits for another one
