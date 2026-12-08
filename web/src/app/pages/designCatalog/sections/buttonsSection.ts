import { ChangeDetectionStrategy, Component } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { Button, type ButtonVariant } from '../../../design/button/button';
import { IconButton, type IconButtonVariant } from '../../../design/iconButton/iconButton';
import { CatalogSection } from '../catalogSection';
import { CatalogSpecimen } from '../catalogSpecimen';

/** Every variant of the text and icon buttons, in each state, and the sizes. */
@Component({
  selector: 'crisol-buttons-section',
  imports: [Button, CatalogSection, CatalogSpecimen, IconButton, TranslocoPipe],
  templateUrl: './buttonsSection.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ButtonsSection {
  protected readonly variants: ButtonVariant[] = ['primary', 'outline', 'secondary', 'soft', 'ghost', 'link', 'danger'];
  protected readonly iconVariants: IconButtonVariant[] = ['soft', 'ghost', 'light', 'secondary', 'accent'];
}
