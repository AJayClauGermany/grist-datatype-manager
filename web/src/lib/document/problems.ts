import type { ChangeError, ColumnName } from "../platform/backend.ts";
import type { OpenError, SaveError } from "../platform/documents.ts";
import { count } from "../ui/words.ts";

const quote = ({ table, column }: ColumnName) => `${table}.${column}`;

/** The name of a file without its folders. */
export const fileName = (path: string) => path.split(/[/\\]/u).at(-1) ?? path;

export const explainOpen = (path: string, error: OpenError) => {
  const name = fileName(path);
  switch (error._tag) {
    case "Missing": {
      return `“${name}” is gone. It may have been moved or renamed.`;
    }
    case "NotGrist": {
      return `“${name}” is not a Grist document.`;
    }
    case "TooOld": {
      return `“${name}” was made by an old version of Grist. Open it once in Grist, which updates it.`;
    }
    case "Unreadable": {
      return `“${name}” cannot be read: ${error.message}`;
    }
  }
};

export const explainChange = (error: ChangeError) => {
  const column = quote(error.column);
  switch (error._tag) {
    case "NoColumn": {
      return `There is no column ${column} any more.`;
    }
    case "NoChoices": {
      return `${column} has no choices any more.`;
    }
    case "NotOffered": {
      return `${column} does not offer “${error.choice}” any more.`;
    }
    case "InUse": {
      return `“${error.choice}” is in use: ${count(error.rows, "row")} of ${column} have it.`;
    }
    case "Unreadable": {
      return `The choices of ${column} are written in a way that this app does not know.`;
    }
  }
};

export const explainSave = (path: string, error: SaveError) => {
  switch (error._tag) {
    case "OpenElsewhere": {
      return `Nothing was saved, because another program has “${fileName(path)}” open and would overwrite the changes. Close it in Grist first, then save again.`;
    }
    case "Refused": {
      return `Nothing was saved, because the document has changed since you opened it. ${explainChange(error.reason)}`;
    }
    case "CannotOpen": {
      return `Nothing was saved. ${explainOpen(path, error.reason)}`;
    }
    case "Failed": {
      return `Nothing was saved: ${error.message}`;
    }
  }
};
