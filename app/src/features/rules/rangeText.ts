// The selection as text for the rules dialogs ("B2:D20").
import type { RangeArg } from "../../shared/api/types";
import { a1 } from "../../shared/address";

export function rangeText(r: RangeArg): string {
  const first = a1(r.firstRow, r.firstCol);
  return r.firstRow === r.lastRow && r.firstCol === r.lastCol ? first : `${first}:${a1(r.lastRow, r.lastCol)}`;
}
