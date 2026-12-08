import { ChangeDetectionStrategy, Component, inject } from '@angular/core';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { AppTile } from '../../../design/appTile/appTile';
import { Avatar, type AvatarSize } from '../../../design/avatar/avatar';
import { Badge, type BadgeTone } from '../../../design/badge/badge';
import { Checkbox } from '../../../design/checkbox/checkbox';
import { ColorDot } from '../../../design/colorDot/colorDot';
import { AuthInput } from '../../../design/input/authInput';
import { PasswordInput } from '../../../design/passwordInput/passwordInput';
import { PasswordStrength } from '../../../design/passwordStrength/passwordStrength';
import { CodeInput } from '../../../design/codeInput/codeInput';
import { Input, type InputAppearance } from '../../../design/input/input';
import { Radio } from '../../../design/radio/radio';
import { SearchBox } from '../../../design/searchBox/searchBox';
import { SearchInput } from '../../../design/searchBox/searchInput';
import { Combobox } from '../../../design/combobox/combobox';
import { ComboboxList } from '../../../design/combobox/comboboxList';
import type { ComboboxCommand, ComboboxOption } from '../../../design/combobox/comboboxItems';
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
    Combobox,
    ComboboxList,
    AuthInput,
    CodeInput,
    PasswordInput,
    PasswordStrength,
    Input,
    Radio,
    SearchBox,
    SearchInput,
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
  protected readonly options: ComboboxOption[] = [
    { key: 'immediate', label: this.transloco.translate('designCatalog.sample.values.immediate') },
    { key: '30', label: this.transloco.translate('designCatalog.sample.values.days30') },
  ];
  protected readonly avatarSizes: AvatarSize[] = ['xs', 'sm', 'md', 'lg', 'xl', '2xl', 'card', 'kanban'];
  protected readonly commands: ComboboxCommand[] = [
    { key: 'searchMore', label: this.transloco.translate('autocomplete.searchMore') },
    { key: 'create', label: this.transloco.translate('autocomplete.create', { text: 'Andes' }) },
  ];
  protected readonly appColors = [0, 1, 2, 3].map((index) => `var(--color-portrait-${index})`);
}
