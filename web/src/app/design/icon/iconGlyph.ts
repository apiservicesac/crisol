import { ChangeDetectionStrategy, Component, input } from '@angular/core';
import type { IconData } from '../../core/registry/iconData';

/**
 * Draws an icon given as data: one component for every glyph, instead of a compiled component per icon. Lucide's
 * glyphs use these six SVG elements.
 */
@Component({
  selector: 'svg[crisol-icon-glyph]',
  template: `
    @for (element of data(); track $index) {
      @let attributes = element[1];
      @switch (element[0]) {
        @case ('path') {
          <svg:path [attr.d]="attributes['d']" />
        }
        @case ('circle') {
          <svg:circle [attr.cx]="attributes['cx']" [attr.cy]="attributes['cy']" [attr.r]="attributes['r']" />
        }
        @case ('ellipse') {
          <svg:ellipse
            [attr.cx]="attributes['cx']"
            [attr.cy]="attributes['cy']"
            [attr.rx]="attributes['rx']"
            [attr.ry]="attributes['ry']"
          />
        }
        @case ('rect') {
          <svg:rect
            [attr.x]="attributes['x']"
            [attr.y]="attributes['y']"
            [attr.width]="attributes['width']"
            [attr.height]="attributes['height']"
            [attr.rx]="attributes['rx']"
            [attr.ry]="attributes['ry']"
          />
        }
        @case ('line') {
          <svg:line
            [attr.x1]="attributes['x1']"
            [attr.y1]="attributes['y1']"
            [attr.x2]="attributes['x2']"
            [attr.y2]="attributes['y2']"
          />
        }
        @case ('polyline') {
          <svg:polyline [attr.points]="attributes['points']" />
        }
      }
    }
  `,
  host: {
    xmlns: 'http://www.w3.org/2000/svg',
    viewBox: '0 0 24 24',
    fill: 'none',
    stroke: 'currentColor',
    'stroke-linecap': 'round',
    'stroke-linejoin': 'round',
    'aria-hidden': 'true',
    '[attr.width]': 'size()',
    '[attr.height]': 'size()',
    '[attr.stroke-width]': 'strokeWidth()',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class IconGlyph {
  readonly data = input.required<IconData>();
  /** Pixels; null lets CSS size it. */
  readonly size = input<number | null>(null);
  readonly strokeWidth = input(1.75);
}
