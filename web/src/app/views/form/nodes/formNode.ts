import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { ExpressionEvaluator } from '../../../core/arch/expressions/expressionEvaluator';
import { ArchElementReader } from '../../../core/arch/archElementReader';
import { FormContext } from '../host/formContext';
import type { WidgetDisplay } from '../../../core/registry/widgetDisplay';
import { ButtonNode } from './buttonNode';
import { FieldNode } from './fieldNode';
import { GroupNode } from './groupNode';
import { NotebookNode } from './notebookNode';
import { TitleNode } from './titleNode';

/**
 * Renders one node of a form arch and recurses into its children. Group and notebook receive the child template
 * instead of importing this component, which keeps the recursion in one place.
 */
@Component({
  selector: 'crisol-form-node',
  imports: [ButtonNode, FieldNode, GroupNode, NotebookNode, TitleNode],
  template: `
    @if (!invisible()) {
      @switch (node().tag) {
        @case ('field') {
          <crisol-field-node [node]="node()" [display]="display()" />
        }
        @case ('group') {
          <crisol-group-node [node]="node()" [childTemplate]="childTemplate" />
        }
        @case ('notebook') {
          <crisol-notebook-node [node]="node()" [childTemplate]="childTemplate" />
        }
        @case ('h1') {
          <crisol-title-node [node]="node()" />
        }
        @case ('separator') {
          <h3 class="mt-5 mb-1 border-b border-line pb-1 text-sm font-semibold text-muted">
            {{ node().attrs['string'] }}
          </h3>
        }
        @case ('label') {
          <span [class.text-muted]="display() !== 'inline'">{{ labelText() }}</span>
        }
        @case ('button') {
          <crisol-button-node [node]="node()" />
        }
        @case ('newline') {}
        @case ('footer') {}
        @default {
          @for (child of children(); track $index) {
            @if (child.element; as element) {
              <crisol-form-node [node]="element" [display]="childDisplay()" />
            } @else {
              {{ child.text }}
            }
          }
        }
      }
    }

    <ng-template #childTemplate let-element let-display="display">
      <crisol-form-node [node]="element" [display]="display" />
    </ng-template>
  `,
  host: { '[class]': 'hostClasses()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FormNode {
  /** Classes of the elements that carry text in wizards; any other element is a block. */
  private static readonly textClasses: Readonly<Record<string, string>> = {
    field: 'contents',
    group: 'contents',
    h3: 'mt-3 mb-1.5 block text-base font-semibold text-ink first:mt-0',
    h4: 'mt-2 mb-1 block font-semibold text-ink',
    h6: 'mb-2 block text-muted',
    p: 'mb-2 block',
    strong: 'inline font-semibold',
    b: 'inline font-semibold',
    span: 'inline',
    label: 'inline',
    code: 'inline rounded-sm bg-sunken px-1 font-mono text-sm break-all',
    button: 'mr-1.5 mb-1.5 inline-block',
  };

  /**
   * Elements styled by an arch class: Odoo's `alert` (a note of the form, such as the warnings of wizards; `alert-warning`
   * a warning, such as the possible duplicates of a contact) and
   * `o_setting_row` (a setting: its title and help on the left, what changes it on the right, as the preferences'
   * Security tab).
   */
  private static readonly classStyles: Readonly<Record<string, string>> = {
    'alert-warning': 'mb-3 block rounded-lg bg-warning-soft px-3 py-2 text-ink',
    alert: 'mb-3 block rounded-lg bg-accent-soft px-3 py-2 text-ink',
    'text-muted': 'mb-2 block text-sm text-muted',
    o_setting_row:
      'mb-4 flex flex-col gap-2 border-b border-line pb-4 last:border-b-0 md:grid md:grid-cols-[minmax(0,1fr)_minmax(0,2fr)] md:items-start md:gap-6',
  };

  private static readonly inlineTags: ReadonlySet<string> = new Set(['span', 'strong', 'b']);

  private readonly form = inject(FormContext);
  readonly node = input.required<ArchElement>();
  readonly display = input<WidgetDisplay>('block');

  protected readonly invisible = computed(() =>
    ExpressionEvaluator.evaluateModifier(this.node().attrs['invisible'], this.form.state.values()),
  );
  /**
   * Elements and the text between them (Odoo's wizard sentences); the button box renders in the control panel, not
   * in the sheet.
   */
  protected readonly children = computed(() =>
    this.node().children.flatMap((child): { element: ArchElement | null; text: string }[] => {
      if (!ArchElementReader.isElement(child)) {
        return child.text.trim() === '' ? [] : [{ element: null, text: child.text }];
      }
      return child.attrs['name'] === 'button_box' ? [] : [{ element: child, text: '' }];
    }),
  );
  protected readonly text = computed(() => ArchElementReader.text(this.node()));
  /** Fields inside a sentence (`<span>`, `<strong>`) read inline, as the possible duplicates of a contact. */
  protected readonly childDisplay = computed<WidgetDisplay>(() =>
    FormNode.inlineTags.has(this.node().tag) ? 'inline' : this.display(),
  );
  /** A `<label>`: its `string`, its text, else the label of the field it is `for`. */
  protected readonly labelText = computed(() => {
    const node = this.node();
    const forField = node.attrs['for'];
    return node.attrs['string'] ?? (this.text() || (forField ? (this.form.fields()[forField]?.string ?? '') : ''));
  });
  /** An invisible element takes no room: its box (an alert's background) goes too. */
  protected readonly hostClasses = computed(() => {
    if (this.invisible()) {
      return 'hidden';
    }
    const node = this.node();
    const classes = new ArchElementReader(node).classes();
    const styled = Object.entries(FormNode.classStyles).find(([name]) => classes.includes(name));
    return styled ? styled[1] : (FormNode.textClasses[node.tag] ?? 'block');
  });
}
