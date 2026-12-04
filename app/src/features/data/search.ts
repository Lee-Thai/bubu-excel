// Text search in the filter list: ignores case and how the diacritics were encoded
// (precomposed "ệ" or "e" + combining marks), like Excel; diacritics still count ("duc" ≠ "đức").

const fold = (s: string) => s.normalize("NFC").toLocaleLowerCase("vi");

/** A matcher for `query`; an empty query matches everything. */
export function textMatcher(query: string): (text: string) => boolean {
  const q = fold(query.trim());
  return (text) => !q || fold(text).includes(q);
}
