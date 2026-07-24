/**
 * Creates a comparer that sorts by the value returned from the selector.
 *
 * This is typically used together with {@link compare} to build
 * multi-key sorting.
 *
 * @example
 * ```ts
 * profiles.sort(compare(
 *     by(p => p.name),
 *     by(p => p.id),
 * ));
 * ```
 */
export function by<T, U>(selector: (value: T) => U): (a: T, b: T) => number {
  return (a, b) => {
    const av = selector(a);
    const bv = selector(b);

    if (av < bv) return -1;
    if (av > bv) return 1;
    return 0;
  };
}

/**
 * Creates a desc comparer from original
 */
export function desc<T>(comparer: (a: T, b: T) => number): (a: T, b: T) => number {
  return (a: T, b: T) => {
    // Reverse comparison
    return comparer(b, a);
  };
}

/**
 * Combines multiple comparers into a single comparer.
 *
 * Each comparer is evaluated in order until one returns a non-zero result,
 * allowing easy multi-key sorting.
 *
 * @example
 * ```ts
 * profiles.sort(compare(
 *     by(p => p.name),
 *     by(p => p.id),
 * ));
 * ```
 */
export function compare<T>(...comparers: Array<(a: T, b: T) => number>): (a: T, b: T) => number {
  return (a, b) => {
    for (const comparer of comparers) {
      const result = comparer(a, b);
      if (result !== 0) {
        return result;
      }
    }
    return 0;
  };
}
