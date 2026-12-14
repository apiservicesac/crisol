import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import type { ArchElement } from '../../../core/api/types/archElement';
import { ExpressionEvaluator } from '../../../core/arch/expressions/expressionEvaluator';
import { ArchElementReader } from '../../../core/arch/archElementReader';
import { RibbonNode } from './ribbonNode';
import { FormContext } from '../host/formContext';
import type { WidgetDisplay } from '../../../core/registry/widgetDisplay';
import { ButtonNode } from './buttonNode';
import { FieldNode } from './fieldNode';
import { GroupNode } from './groupNode';
import { NotebookNode } from './notebookNode';
import { TitleNode } from './titleNode';

@Component({
  selector: 'crisol-form-node',
  imports: [ButtonNode, FieldNode, GroupNode, NotebookNode, TitleNode, RibbonNode],
  templateUrl: './formNode.html',
  host: { '[class]': 'hostClasses()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FormNode {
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

  private static readonly classStyles: Readonly<Record<string, string>> = {
    'alert-warning': 'mb-3 block rounded-md bg-warning-soft px-3 py-2 text-ink',
    'alert-danger': 'mb-3 block rounded-md bg-danger-soft px-3 py-2 text-ink',
    'alert-success': 'mb-3 block rounded-md bg-success-soft px-3 py-2 text-ink',
    alert: 'mb-3 block rounded-md bg-info-soft px-3 py-2 text-ink',
    'text-muted': 'mb-2 block text-sm text-muted',
    row: 'mt-2 grid grid-cols-[minmax(0,11rem)_minmax(0,1fr)] items-center gap-3 [&>label]:text-muted',
    'd-inline-flex': 'mr-5 inline-flex items-center gap-1.5 [&_label]:text-ink',
    oe_title:
      'mb-3 flow-root [&_[role=radiogroup]]:mt-0.5 [&_[role=radiogroup]]:mb-1.5 [&_[role=radiogroup]]:min-h-0 [&_[role=radiogroup]]:text-sm [&_[role=radiogroup]]:text-muted',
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
  protected readonly children = computed(() =>
    this.node().children.flatMap((child): { element: ArchElement | null; text: string }[] => {
      if (!ArchElementReader.isElement(child)) {
        return child.text.trim() === '' ? [] : [{ element: null, text: child.text }];
      }
      return child.attrs['name'] === 'button_box' ? [] : [{ element: child, text: '' }];
    }),
  );
  protected readonly text = computed(() => ArchElementReader.text(this.node()));
  protected readonly childDisplay = computed<WidgetDisplay>(() =>
    FormNode.inlineTags.has(this.node().tag) ? 'inline' : this.display(),
  );
  protected readonly labelText = computed(() => {
    const node = this.node();
    const forField = node.attrs['for'];
    return node.attrs['string'] ?? (this.text() || (forField ? (this.form.fields()[forField]?.string ?? '') : ''));
  });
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
