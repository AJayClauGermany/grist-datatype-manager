---
id: DATA-002
title: Only choices are written to a Grist document
domain: data
rules: false
files: ["crates/grist/**"]
---

## Context

The app opens documents that belong to another program, and that people depend on. Grist checks and recalculates everything when it changes a row, a type or a formula. A program that writes to the same file directly skips all of that, and can leave a document that no longer agrees with itself.

Choices are different. They are JSON that only says what to offer and how to show it. Nothing is calculated from them. A test with a Grist server showed that it accepts them from outside.

## Decision

The app only ever changes the field `widgetOptions` in Grist's lists of columns and of fields on pages, and in it only the choices and their colours. Rows, types, formulas and names are read, and pointed out, but never written.

Every connection that can write gets a function that SQLite asks before each step. It refuses everything but reading and this one update. A copy of the file is made before, and nothing is written while another program has the file open.

## Instead of

- **Writing through Grist's API.** It could change anything safely, with undo. But Grist Desktop picks a random port and refuses other programs, so people would have to set that up. Reconsider this if the app should ever change rows or types.
- **Being careful.** Reviews would have to find every query that writes. SQLite finds them itself.

## Consequences

- What the app finds, such as a formula that cannot work, still has to be corrected in Grist.
- A choice cannot be renamed, because Grist also renames it in the rows.
- Grist's undo does not know the changes. The copy replaces it.

## Enforced by

- `crates/grist/src/save.rs` has the function, and its tests try to write something else.
- `deny.toml` keeps rusqlite out of every other crate.
