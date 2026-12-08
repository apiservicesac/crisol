/** The outline and fill of a statusbar step by its place: an arrow, the first without a notch, the last without a tip. */
export class StatusbarShape {
  private static readonly single = { outer: 'rounded-md px-3.5', inner: 'rounded-[5px]' };
  private static readonly first = {
    outer: 'status-arrow-first rounded-l-md pr-3.5 pl-3.5',
    inner: 'status-arrow-first rounded-l-[5px]',
  };
  private static readonly last = {
    outer: '-ml-2 status-arrow-last rounded-r-md pr-3.5 pl-5.5',
    inner: 'status-arrow-last rounded-r-[5px]',
  };
  private static readonly middle = { outer: '-ml-2 status-arrow pr-3.5 pl-5.5', inner: 'status-arrow' };

  static of(first: boolean, last: boolean): { outer: string; inner: string } {
    if (first && last) {
      return StatusbarShape.single;
    }
    if (first) {
      return StatusbarShape.first;
    }
    return last ? StatusbarShape.last : StatusbarShape.middle;
  }
}
