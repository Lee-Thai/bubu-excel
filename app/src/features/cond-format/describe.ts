// One-line Vietnamese description of a conditional formatting rule, for the list.
import type { CondRule } from "../../shared/api/types";
import { vi } from "../../shared/i18n/vi";

const t = vi.condFormat.describe;

export function describeRule(rule: CondRule): string {
  switch (rule.kind) {
    case "duplicate":
      return t.duplicate;
    case "unique":
      return t.unique;
    case "formula":
      return t.formula(rule.formula);
    case "dataBar":
      return t.dataBar;
    case "other":
      return vi.condFormat.other(rule.name);
    case "compare": {
      const two = rule.op === "between" || rule.op === "notBetween";
      return `${t.compare[rule.op]}${rule.value}${two ? ` ${vi.condFormat.and} ${rule.value2 ?? ""}` : ""}`;
    }
  }
}
