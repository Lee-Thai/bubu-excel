// The alert dialogs the workbook store shows (formula problems, open and save failures).
import type { FormulaIssue } from "../api/types";
import { vi } from "../i18n/vi";
import { showAlert } from "./alerts";

const t = vi.alerts;

/** A formula that was not written. Resolves true if the user wants to fix it. */
export async function formulaRefused(issue: Extract<FormulaIssue, { kind: "syntax" | "missingSheet" | "partOfArray" }>, text: string): Promise<boolean> {
  if (issue.kind === "partOfArray") {
    // Like Excel: the edit is dropped and the array stays as it was.
    await showAlert({ icon: "error", title: t.arrayTitle, message: t.partOfArray, buttons: [{ id: "ok", label: t.ok, primary: true }] });
    return false;
  }
  if (issue.kind === "missingSheet") {
    // The formula was not written: reopen it so the sheet name can be corrected (Esc drops it).
    await showAlert({
      icon: "error",
      title: t.missingSheetTitle,
      message: t.missingSheet(issue.sheet),
      code: text,
      buttons: [{ id: "ok", label: t.ok, primary: true }],
    });
    return true;
  }
  const answer = await showAlert({
    icon: "error",
    title: t.syntaxTitle,
    message: t.syntax,
    code: text,
    buttons: [
      { id: "cancel", label: t.cancel },
      { id: "fix", label: t.fix, primary: true },
    ],
  });
  return answer === "fix";
}

/** A value refused by the cell's data validation. Resolves "force" to write it anyway
 *  (warning/information rules only), "retry" to edit it again, null to drop it. */
export async function validationRefused(issue: Extract<FormulaIssue, { kind: "invalid" }>): Promise<"force" | "retry" | null> {
  const message = issue.message || t.invalid;
  const title = issue.title || t.invalidTitle;
  if (issue.style === "stop") {
    const answer = await showAlert({
      icon: "error",
      title,
      message,
      buttons: [
        { id: "cancel", label: t.cancel },
        { id: "retry", label: t.retry, primary: true },
      ],
    });
    return answer === "retry" ? "retry" : null;
  }
  if (issue.style === "warning") {
    const answer = await showAlert({
      icon: "warn",
      title,
      message: `${message} ${t.invalidWarn}`,
      buttons: [
        { id: "cancel", label: t.cancel },
        { id: "retry", label: t.no },
        { id: "force", label: t.yes, primary: true },
      ],
    });
    return answer === "cancel" ? null : answer;
  }
  const answer = await showAlert({
    icon: "info",
    title,
    message,
    buttons: [
      { id: "cancel", label: t.cancel },
      { id: "force", label: t.ok, primary: true },
    ],
  });
  return answer === "force" ? "force" : null;
}

/** The formula just written in `cell` is part of a circular reference. Resolves true to go to the cell. */
export async function circularWarning(cell: string, text: string): Promise<boolean> {
  const answer = await showAlert({
    icon: "warn",
    title: t.circularTitle,
    message: t.circular(cell),
    code: `${cell}: ${text}`,
    buttons: [
      { id: "show", label: t.showCell },
      { id: "ok", label: t.ok, primary: true },
    ],
  });
  return answer === "show";
}

export async function openFailed(): Promise<void> {
  await showAlert({
    icon: "error",
    title: t.openTitle,
    message: t.openFailed,
    buttons: [{ id: "close", label: t.close, primary: true }],
  });
}

/** Resolves true if the user wants to save a copy elsewhere. */
export async function saveFailed(): Promise<boolean> {
  const answer = await showAlert({
    icon: "info",
    title: t.saveTitle,
    message: t.saveFailed,
    buttons: [
      { id: "cancel", label: t.cancel },
      { id: "copy", label: t.saveCopy, primary: true },
    ],
  });
  return answer === "copy";
}

/** Any other failure: shows the message from the backend. */
export async function errorAlert(message: string): Promise<void> {
  await showAlert({
    icon: "error",
    title: t.errorTitle,
    message,
    buttons: [{ id: "ok", label: t.ok, primary: true }],
  });
}

/** "Lưu thay đổi trước khi đóng?" for the workbook `name`. */
export function askSaveChanges(name: string): Promise<"save" | "discard" | "cancel" | null> {
  return showAlert({
    icon: "warn",
    title: t.closeTitle,
    message: t.closeUnsaved(name),
    buttons: [
      { id: "discard", label: t.dontSave },
      { id: "cancel", label: t.cancel },
      { id: "save", label: t.save, primary: true },
    ],
  });
}

/** Saving over a file that has parts the app cannot keep. Resolves "copy" to save a copy
 *  instead (the original keeps them), "save" to save anyway, null to cancel. */
export async function partsWouldBeLost(parts: string[]): Promise<"copy" | "save" | null> {
  const names = parts.map((p) => t.parts[p as keyof typeof t.parts] ?? p);
  const answer = await showAlert({
    icon: "warn",
    title: t.partsTitle,
    message: t.partsLost(names.join(", ")),
    buttons: [
      { id: "cancel", label: t.cancel },
      { id: "save", label: t.saveAnyway },
      { id: "copy", label: t.saveCopy, primary: true },
    ],
  });
  return answer === "copy" || answer === "save" ? answer : null;
}

/** An old .xls file was opened: formatting is lost and saving makes a new .xlsx. */
export async function xlsOpened(formulasAsValues: number): Promise<void> {
  await showAlert({
    icon: "info",
    title: vi.print.xlsTitle,
    message: vi.print.xls(formulasAsValues),
    buttons: [{ id: "ok", label: t.ok, primary: true }],
  });
}
