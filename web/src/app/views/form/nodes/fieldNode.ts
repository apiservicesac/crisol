import { NgComponentOutlet } from '@angular/common';
import { FieldPresentation } from '../../../core/format/fieldPresentation';
import { ChangeDetectionStrategy, Component, computed, inject, input, resource } from '@angular/core';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { ExpressionEvaluator } from '../../../core/arch/expressions/expressionEvaluator';
import { FieldFormatter } from '../../../core/format/fieldFormatter';
import { DeveloperModeStore } from '../../../core/preferences/developerModeStore';
import { ArchElementReader } from '../../../core/arch/archElementReader';
import { FormContext } from '../host/formContext';
import { FieldWidgetResolver } from '../../../core/registry/fieldWidgetResolver';
import type { WidgetDisplay } from '../../../core/registry/widgetDisplay';

/** A field with its label (in groups) and the widget of its type; read-only simple values render as text. */
@Component({
  selector: 'crisol-field-node',
  imports: [NgComponentOutlet],
  template: `
    @if (field(); as currentField) {
      <div [class]="containerClasses()">
        @if (labeled()) {
          <label
            class="text-ui text-muted max-md:text-xs"
            [class.text-danger]="invalid()"
            [for]="inputId()"
            [attr.title]="labelHint()"
          >
            {{ label() }}
            @if (required() && !readonly()) {
              <span class="text-danger" aria-hidden="true"> *</span>
            }
          </label>
        }
        @if (showsText() && display() === 'inline') {
          <span class="font-semibold" [id]="inputId()">{{ readonlyText() }}</span>
        } @else if (showsText()) {
          <div
            class="flex min-h-8 items-center px-0.5"
            [class.text-4xl]="display() === 'title'"
            [class.font-semibold]="display() === 'title'"
            [class.tracking-tight]="display() === 'title'"
            [class.text-subtle]="readonlyText() === ''"
            [id]="inputId()"
          >
            {{ readonlyText() || '—' }}
          </div>
        } @else {
          <ng-container *ngComponentOutlet="widget(); inputs: widgetInputs()" />
        }
      </div>
    }
  `,
  host: { class: 'contents' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FieldNode {
  private static readonly textWhenReadonly = new Set([
    'char',
    'text',
    'html',
    'integer',
    'float',
    'monetary',
    'date',
    'datetime',
    'selection',
    'many2one',
  ]);
  private readonly form = inject(FormContext);
  private readonly formatter = inject(FieldFormatter);
  private readonly developerMode = inject(DeveloperModeStore);
  private readonly widgets = inject(FieldWidgetResolver);

  readonly node = input.required<ArchElement>();
  readonly display = input<WidgetDisplay>('block');

  protected readonly fieldName = computed(() => this.node().attrs['name'] ?? '');
  protected readonly field = computed(() => this.form.fields()[this.fieldName()]);
  protected readonly inputId = computed(() => `${this.form.idPrefix()}${this.fieldName()}`);
  protected readonly label = computed(() => this.node().attrs['string'] ?? this.field()?.string ?? this.fieldName());
  protected readonly readonly = computed(
    () =>
      !this.form.editable() ||
      Boolean(this.field()?.readonly) ||
      ExpressionEvaluator.evaluateModifier(this.node().attrs['readonly'], this.form.state.values()),
  );
  protected readonly required = computed(
    () =>
      Boolean(this.field()?.required) ||
      ExpressionEvaluator.evaluateModifier(this.node().attrs['required'], this.form.state.values()),
  );
  protected readonly invalid = computed(() => this.form.invalidFieldNames().has(this.fieldName()));
  protected readonly labelHint = computed(() => {
    const help = this.field()?.help ?? '';
    return this.developerMode.enabled() ? `${this.fieldName()}${help ? ` · ${help}` : ''}` : help || null;
  });
  protected readonly showsText = computed(() => {
    const field = this.field();
    return (
      this.readonly() &&
      field !== undefined &&
      FieldNode.textWhenReadonly.has(field.type) &&
      !this.widgets.isNamed(this.node().attrs['widget'])
    );
  });
  protected readonly readonlyText = computed(() => {
    const field = this.field();
    return field
      ? this.formatter.format(
          this.form.state.values()[this.fieldName()],
          FieldPresentation.of(this.node(), field),
          this.form.state.values(),
        )
      : '';
  });
  /** The arch's widget, else the field type's (a many2many in a cell of an edited list shows its tags, as Odoo). */
  private readonly widgetDefinition = computed(() =>
    this.widgets.find(this.field()?.type ?? 'char', this.node().attrs['widget'], this.display()),
  );
  private readonly loadedWidget = resource({
    params: () => this.widgetDefinition() ?? undefined,
    loader: ({ params }) => this.widgets.load(params),
  });
  protected readonly widget = computed(() => (this.loadedWidget.hasValue() ? this.loadedWidget.value() : null));
  /** Odoo's `oe_avatar`: the record's picture floats to the top right of the sheet. */
  private readonly isAvatar = computed(() => new ArchElementReader(this.node()).hasClass('oe_avatar'));
  protected readonly widgetInputs = computed(() => ({
    fieldName: this.fieldName(),
    field: this.field(),
    node: this.node(),
    readonly: this.readonly(),
    invalid: this.invalid(),
    inputId: this.inputId(),
    display: this.display(),
  }));
  /** A field of a group has its label beside it, unless the arch says `nolabel="1"` (it then takes the row). */
  protected readonly labeled = computed(
    () => this.display() === 'row' && !new ArchElementReader(this.node()).isTrue('nolabel'),
  );
  protected readonly containerClasses = computed(() => {
    switch (this.labeled() ? 'row' : this.display() === 'row' ? 'block' : this.display()) {
      case 'row':
        return 'flex flex-col border-b border-line py-2 md:grid md:min-h-9 md:grid-cols-[150px_minmax(0,1fr)] md:items-center md:border-b-0 md:py-0';
      case 'title':
      case 'cell':
        return 'block';
      case 'inline':
        return 'inline';
      default:
        return this.isAvatar() ? 'float-right mb-2 ml-4 block' : 'block py-1';
    }
  });
}
