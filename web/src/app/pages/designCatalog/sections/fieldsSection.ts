import { ChangeDetectionStrategy, Component } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { CatalogSection } from '../catalogSection';
import { FieldStates, type FieldStatesMode } from '../fieldStates';

/** The field widgets of forms (every field type and named widget) side by side in each state. */
@Component({
  selector: 'crisol-fields-section',
  imports: [CatalogSection, FieldStates, TranslocoPipe],
  template: `
    <crisol-catalog-section sectionId="fields">
      <div class="grid gap-4 xl:grid-cols-2">
        @for (mode of modes; track mode) {
          <div class="rounded-xl border border-line bg-surface p-4">
            <h3 class="mb-3 text-md font-semibold">{{ 'designCatalog.fieldModes.' + mode | transloco }}</h3>
            <crisol-field-states [mode]="mode" />
          </div>
        }
      </div>
    </crisol-catalog-section>
  `,
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FieldsSection {
  protected readonly modes: FieldStatesMode[] = ['editable', 'readonly', 'invalid', 'empty', 'dirty'];
}
