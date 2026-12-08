import { NgComponentOutlet } from '@angular/common';
import { HelpTip } from '../../../design/helpTip/helpTip';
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
  imports: [HelpTip, NgComponentOutlet],
  template: `
    @if (field(); as currentField) {
      <div [class]="containerClasses()">
        @if (labeled()) {
          <span class="text-base max-md:text-sm" [class]="tallWidget() ? 'md:pt-1.5' : ''">
            <label [class]="invalid() ? 'text-danger' : 'text-label'" [for]="inputId()">{{ label() }}</label>
            @if (help() || technicalName()) {
              <crisol-help-tip [help]="help()" [technicalName]="technicalName()" />
            }
          </span>
        }
        @if (showsText() && display() === 'inline') {
          <span class="font-semibold" [id]="inputId()">{{ readonlyText() }}</span>
        } @else if (showsText()) {
          <div
            class="flex min-h-8 items-center px-0.5"
            [class.text-2xl]="display() === 'title'"
            [class.font-semibold]="display() === 'title'"
            [class.tracking-tight]="display() === 'title'"
            [class.text-subtle]="readonlyText() === ''"
            [id]="inputId()"
          >
            {{ readonlyText() }}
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
  private static readonly tallTypes = new Set(['text', 'html', 'image', 'one2many', 'many2many']);
  private static readonly tallWidgets = new Set(['code', 'attachment_preview']);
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
  protected readonly invalid = computed(() => this.form.invalidFieldNames().has(this.fieldName()));
  protected readonly help = computed(() => this.field()?.help ?? '');
  /** The field's technical name, shown with its help in developer mode. */
  protected readonly technicalName = computed(() => (this.developerMode.enabled() ? this.fieldName() : ''));
  /** Widgets taller than a line (texts, code, images, lists): their label sits at the top, as Odoo's. */
  protected readonly tallWidget = computed(() => {
    const widget = this.node().attrs['widget'] ?? '';
    return FieldNode.tallTypes.has(this.field()?.type ?? '') || FieldNode.tallWidgets.has(widget);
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
  /** Odoo's `oe_avatar`: the record's picture sits left of the title, as Odoo 19 and 20 Enterprise. */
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
        return (
          'flex flex-col border-b border-line py-2 md:grid md:min-h-9 md:label-row md:border-b-0 md:py-0 ' +
          (this.tallWidget() ? 'md:items-start' : 'md:items-center')
        );
      case 'title':
      case 'cell':
        return 'block';
      case 'inline':
        return 'inline';
      default:
        return this.isAvatar() ? 'float-left mr-5 mb-3 block' : 'block py-1';
    }
  });
}
