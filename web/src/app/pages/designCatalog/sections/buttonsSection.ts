import { ChangeDetectionStrategy, Component } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { Button, type ButtonVariant } from '../../../design/button/button';
import { IconButton, type IconButtonVariant } from '../../../design/iconButton/iconButton';
import { CatalogSection } from '../catalogSection';
import { CatalogSpecimen } from '../catalogSpecimen';

@Component({
  selector: 'crisol-buttons-section',
  imports: [Button, CatalogSection, CatalogSpecimen, IconButton, TranslocoPipe],
  templateUrl: './buttonsSection.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ButtonsSection {
  protected readonly variants: ButtonVariant[] = ['primary', 'secondary', 'outline', 'light', 'link', 'danger'];
  protected readonly iconVariants: IconButtonVariant[] = ['light', 'muted', 'accent'];
}
