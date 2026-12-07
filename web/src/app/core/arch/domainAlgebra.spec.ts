import { domainAnd, domainOr } from './domainAlgebra';

describe('domain algebra', () => {
  it('ANDs by concatenation', () => {
    expect(domainAnd([[['a', '=', 1]], [['b', '=', 2]]])).toEqual([
      ['a', '=', 1],
      ['b', '=', 2],
    ]);
  });

  it('ORs in prefix notation and makes implicit ANDs explicit', () => {
    expect(
      domainOr([
        [['a', '=', 1]],
        [
          ['b', '=', 2],
          ['c', '=', 3],
        ],
      ]),
    ).toEqual(['|', ['a', '=', 1], '&', ['b', '=', 2], ['c', '=', 3]]);
  });

  it('treats an empty operand of OR as "everything"', () => {
    expect(domainOr([[['a', '=', 1]], []])).toEqual([]);
  });
});
