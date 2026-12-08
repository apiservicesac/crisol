/** An icon as data (the `lucide` package's): the SVG elements of a 24×24 glyph drawn with `currentColor` strokes. */
export type IconData = readonly (readonly [
  tag: string,
  attributes: Readonly<Record<string, string | number | undefined>>,
])[];
