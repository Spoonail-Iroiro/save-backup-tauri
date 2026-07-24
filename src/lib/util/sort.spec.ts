import { describe, expect, it } from 'vitest';
import { by, compare, desc } from './sort';

type TestObject = {
  id: number;
  name: string;
  created_at: string; // Should be conevrted into BigInt
};

function get_test_data1(): TestObject[] {
  return [
    {
      id: 1,
      name: 'Alice',
      created_at: '5431'
    },
    {
      id: 3,
      name: 'Cat',
      created_at: '12345'
    },
    {
      id: 0,
      name: 'Bob',
      created_at: '12345'
    }
  ];
}

describe('by', () => {
  it('sorts by selected key', () => {
    const data = get_test_data1();

    data.sort(by((obj) => obj.id));
    expect(data.map((obj) => obj.id)).toStrictEqual([0, 1, 3]);
  });
});

describe('desc', () => {
  it('makes comparer desc order', () => {
    const data = get_test_data1();

    data.sort(desc(by((obj) => obj.name)));
    expect(data.map((obj) => obj.id)).toStrictEqual([3, 0, 1]);
  });
});

describe('compare', () => {
  it('combines multiple comparers', () => {
    const data = get_test_data1();

    // Bob and Cat has the same created_at, but ordered by the second comparer (for name),
    //   the result must be [Bob, Cat, Alice]
    data.sort(
      compare(
        desc(by((obj) => BigInt(obj.created_at))),
        by((obj) => obj.name)
      )
    );

    expect(data.map((obj) => obj.id)).toStrictEqual([0, 3, 1]);
  });
});
