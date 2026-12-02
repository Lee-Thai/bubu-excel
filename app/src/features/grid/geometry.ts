// Kích thước hàng/cột: mặc định đều nhau, chỉ lưu những hàng/cột đã đổi (lưu thưa),
// nên tính vị trí của hàng 1.000.000 vẫn nhanh.

export class AxisSizes {
  private overrides = new Map<number, number>();
  private sorted: number[] = [];
  /** prefix[i] = tổng (size - default) của sorted[0..=i]. */
  private prefix: number[] = [];

  constructor(
    readonly count: number,
    readonly defaultSize: number,
    initial: Iterable<[number, number]> = [],
  ) {
    for (const [i, s] of initial) this.overrides.set(i, s);
    this.rebuild();
  }

  private rebuild() {
    this.sorted = [...this.overrides.keys()].sort((a, b) => a - b);
    let acc = 0;
    this.prefix = this.sorted.map((i) => (acc += (this.overrides.get(i) ?? this.defaultSize) - this.defaultSize));
  }

  size(i: number): number {
    return this.overrides.get(i) ?? this.defaultSize;
  }

  set(i: number, size: number) {
    if (size === this.defaultSize) this.overrides.delete(i);
    else this.overrides.set(i, size);
    this.rebuild();
  }

  /** Tổng chênh lệch của các mục đã đổi có chỉ số < i. */
  private deltaBefore(i: number): number {
    let lo = 0;
    let hi = this.sorted.length;
    while (lo < hi) {
      const mid = (lo + hi) >> 1;
      if (this.sorted[mid] < i) lo = mid + 1;
      else hi = mid;
    }
    return lo === 0 ? 0 : this.prefix[lo - 1];
  }

  /** Toạ độ mép đầu của mục i (tính từ 1). */
  start(i: number): number {
    return (i - 1) * this.defaultSize + this.deltaBefore(i);
  }

  end(i: number): number {
    return this.start(i) + this.size(i);
  }

  total(): number {
    return this.start(this.count + 1);
  }

  /** Mục chứa toạ độ px (kẹp trong [1, count]). */
  indexAt(px: number): number {
    if (px <= 0) return 1;
    let lo = 1;
    let hi = this.count;
    while (lo < hi) {
      const mid = (lo + hi + 1) >> 1;
      if (this.start(mid) <= px) lo = mid;
      else hi = mid - 1;
    }
    return lo;
  }
}
