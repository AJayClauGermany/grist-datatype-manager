# Proposal

## Why

New names, such as another contributor, reach a Grist document as rows before anyone adds them to the list of choices of their column. Grist then marks them as invalid, one cell at a time, and says nothing about choices that nobody uses any more, formulas that are slow, or a copy of a document that has drifted from its template.

## What Changes

- Someone opens a `.grist` file from their computer and sees its tables, columns, types and formulas, and how they refer to each other. No rows are shown.
- The app lists values that are missing from the choices of their column, and choices that no row uses. Each can be approved or ignored.
- The colours of choices are shown as in Grist, and can be changed.
- Every formula is read, but never run. The app says which cannot work, which are heavy, and why: rows of other tables that it goes through, or parts of Python that are slow.
- Two documents, or two tables of one document, are compared. Missing choices and different colours can be taken over.
- Approved changes are written to the file at once, after a copy of it was made. They only concern the lists of choices and their colours.

## Left out

- Changing rows, formulas, types or names of columns. The app points these out, and Grist changes them.
- Renaming a choice, because that changes rows.
- Running formulas. Grist has a formula timer for that, below its document settings.
- Documents on a Grist server, and `.grist` files in a browser. The app reads files on this computer.

## Question

Can another program change the choices in a `.grist` file so that Grist accepts them, and can it be certain that nothing else changed?

## Capabilities

New:

- `documents`: opening a Grist document, seeing what it consists of, and saving approved changes safely.
- `choices`: values that are missing from a list of choices, choices without a use, and colours.
- `formulas`: what each formula reads, whether it can work, and how heavy it is.
- `comparison`: how two documents or tables differ, and taking over choices and colours.
