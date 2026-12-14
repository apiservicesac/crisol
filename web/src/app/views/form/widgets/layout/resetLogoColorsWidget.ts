import { ChangeDetectionStrategy, Component } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { Button } from '../../../../design/button/button';
import { FieldWidget } from '../fieldWidget';

@Component({
  selector: 'crisol-reset-logo-colors-widget',
  imports: [Button, TranslocoPipe],
  template: `
    @if (value() === true) {
      <button crisol-button type="button" variant="link" (click)="reset()">
        {{ 'layout.resetLogoColors' | transloco }}
      </button>
    }
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ResetLogoColorsWidget extends FieldWidget {
  private static readonly colors: readonly (readonly [string, string])[] = [
    ['primary_color', 'logo_primary_color'],
    ['secondary_color', 'logo_secondary_color'],
  ];

  protected reset(): void {
    const values = this.form.state.values();
    for (const [color, logoColor] of ResetLogoColorsWidget.colors) {
      const logo = values[logoColor];
      if (typeof logo === 'string' && logo !== '') {
        this.form.state.setValue(color, logo);
        void this.form.fieldChanged(color);
      }
    }
  }
}
