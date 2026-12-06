import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { ModelApi } from '../../../core/api/modelApi';
import { isRecordObject } from '../../../core/api/narrow';
import type { FieldDescription } from '../../../core/api/types/fieldDescription';
import { FieldFormatter } from '../../../core/format/fieldFormatter';
import { FieldWidget } from './fieldWidget';

/** One changed field of an audit entry. */
interface AuditChange {
  name: string;
  label: string;
  before: string;
  after: string;
}

/**
 * The `changes` of an audit entry field by field, as Odoo's tracking values: the field's label in the user's
 * language, the value before and the value after (a creation has only the values given).
 */
@Component({
  selector: 'crisol-audit-changes-widget',
  imports: [TranslocoPipe],
  template: `
    @if (changes().length === 0) {
      <p class="py-2 text-muted">{{ 'values.none' | transloco }}</p>
    } @else {
      <div class="overflow-x-auto">
        <table class="w-full border-collapse">
          <thead>
            <tr class="text-left text-sm text-muted">
              <th class="h-9 border-b border-line px-2 font-semibold">{{ 'audit.field' | transloco }}</th>
              <th class="h-9 border-b border-line px-2 font-semibold">{{ 'audit.before' | transloco }}</th>
              <th class="h-9 border-b border-line px-2 font-semibold">{{ 'audit.after' | transloco }}</th>
            </tr>
          </thead>
          <tbody>
            @for (change of changes(); track change.name) {
              <tr>
                <td class="h-9 border-b border-line px-2" [attr.title]="change.name">{{ change.label }}</td>
                <td class="h-9 border-b border-line px-2 text-muted">{{ change.before }}</td>
                <td class="h-9 border-b border-line px-2">{{ change.after }}</td>
              </tr>
            }
          </tbody>
        </table>
      </div>
    }
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class AuditChangesWidget extends FieldWidget {
  private readonly modelApi = inject(ModelApi);
  private readonly formatter = inject(FieldFormatter);

  /** The audited model, from the entry's `model` field. */
  private readonly auditedModel = computed(() => {
    const model = this.form.state.values()['model'];
    return typeof model === 'string' ? model : '';
  });
  private readonly auditedFields = injectQuery(() => ({
    ...this.modelApi.fieldsQuery(this.auditedModel()),
    enabled: this.auditedModel() !== '',
  }));

  protected readonly changes = computed<AuditChange[]>(() => {
    const value: unknown = this.value();
    if (!isRecordObject(value)) {
      return [];
    }
    const fields = this.auditedFields.data() ?? {};
    return Object.entries(value).map(([name, change]) => {
      const field = fields[name];
      const tracked = isRecordObject(change) && 'new' in change;
      return {
        name,
        label: field?.string ?? name,
        before: tracked ? this.text(change['old'], field) : '',
        after: this.text(tracked ? change['new'] : change, field),
      };
    });
  });

  private text(value: unknown, field: FieldDescription | undefined): string {
    if (value === null || value === undefined || value === false) {
      return '';
    }
    if (Array.isArray(value)) {
      return value.map((item) => (typeof item === 'number' ? `#${item}` : String(item))).join(', ');
    }
    if (typeof value === 'object') {
      return JSON.stringify(value);
    }
    if (field?.type === 'many2one' && typeof value === 'number') {
      return `#${value}`;
    }
    if (typeof value === 'string' || typeof value === 'number' || typeof value === 'boolean') {
      return field ? this.formatter.format(value, field) : String(value);
    }
    return '';
  }
}
