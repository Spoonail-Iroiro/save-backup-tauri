export function range(start: number, end: number): number[] {
  const len = end - start;
  const arr: number[] = Array(len);
  for (let i = 0; i < arr.length; i++) {
    arr[i] = start + i;
  }
  return arr;
}
