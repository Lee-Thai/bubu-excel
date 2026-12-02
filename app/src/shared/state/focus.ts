// Trả focus về lưới (ô input ẩn) từ các phần khác, ví dụ thanh công thức.
let focusGridFn: () => void = () => {};

export function registerGridFocus(fn: () => void) {
  focusGridFn = fn;
}

export function focusGrid() {
  focusGridFn();
}
