// Returns focus to the grid (its hidden input) from other parts, e.g. the formula bar.
let focusGridFn: () => void = () => {};

export function registerGridFocus(fn: () => void) {
  focusGridFn = fn;
}

export function focusGrid() {
  focusGridFn();
}
