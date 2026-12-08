import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { AppTile } from '../../../design/appTile/appTile';
import { Avatar } from '../../../design/avatar/avatar';
import { Badge, type BadgeTone } from '../../../design/badge/badge';
import { Checkbox } from '../../../design/checkbox/checkbox';
import { ColorDot } from '../../../design/colorDot/colorDot';
import { FieldLabel } from '../../../design/fieldLabel/fieldLabel';
import { Input, type InputAppearance } from '../../../design/input/input';
import { Radio } from '../../../design/radio/radio';
import { SearchBox } from '../../../design/searchBox/searchBox';
import { SearchInput } from '../../../design/searchBox/searchInput';
import { Select, type SelectOption } from '../../../design/select/select';
import { Tag } from '../../../design/tag/tag';
import { Toggle } from '../../../design/toggle/toggle';
import { Tooltip } from '../../../design/tooltip/tooltip';
import { CatalogSection } from '../catalogSection';
import { CatalogSpecimen } from '../catalogSpecimen';

/** The design layer's controls on their own: text inputs, selects, checkboxes, toggles, radios, tags and badges. */
@Component({
  selector: 'crisol-controls-section',
  imports: [
    AppTile,
    Avatar,
    Badge,
    CatalogSection,
    CatalogSpecimen,
    Checkbox,
    ColorDot,
    FieldLabel,
    Input,
    Radio,
    SearchBox,
    SearchInput,
    Select,
    Tag,
    Toggle,
    Tooltip,
    TranslocoPipe,
  ],
  templateUrl: './controlsSection.html',
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ControlsSection {
  protected readonly appearances: InputAppearance[] = ['boxed', 'inline'];
  protected readonly tones: BadgeTone[] = ['neutral', 'accent', 'info', 'success', 'warning', 'danger'];
  protected readonly colors = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
  private readonly transloco = inject(TranslocoService);
  protected readonly options: SelectOption[] = [
    { value: 'immediate', label: this.transloco.translate('designCatalog.sample.values.immediate') },
    { value: '30', label: this.transloco.translate('designCatalog.sample.values.days30') },
  ];
  protected readonly appColors = [0, 1, 2, 3].map((index) => `var(--color-portrait-${index})`);
}
