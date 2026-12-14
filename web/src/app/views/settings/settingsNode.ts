import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { AddonOutlet } from '../shared/addonOutlet';
import { RegistryTokens } from '../../core/registry/registryTokens';
import { InstalledAddons } from '../../core/registry/installedAddons';
import { ArchButtonRunner } from '../../core/actions/archButtonRunner';
import { ArchButtonHost } from '../../core/actions/archButtonHost';
import { FieldPresentation } from '../../core/format/fieldPresentation';
import type { ArchNode } from '../../core/api/types/archNode';
import { ExpressionEvaluator } from '../../core/arch/expressions/expressionEvaluator';
import { FieldFormatter } from '../../core/format/fieldFormatter';
import { Button } from '../../design/button/button';
import { Icon } from '../../design/icon/icon';
import { FormContext } from '../form/host/formContext';
import { FieldNode } from '../form/nodes/fieldNode';
import { ArchElementReader } from '../../core/arch/archElementReader';
import { HighlightText } from './highlightText';
import { SearchableSetting } from './searchableSetting';
import { SettingsBlock } from './settingsBlock';

@Component({
  selector: 'crisol-settings-node',
  imports: [AddonOutlet, Button, FieldNode, HighlightText, Icon, SearchableSetting, SettingsBlock],
  templateUrl: './settingsNode.html',
  host: { class: 'contents' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SettingsNode {
  private static readonly rowClasses = 'mt-2 grid grid-cols-[minmax(0,10rem)_minmax(0,1fr)] items-center gap-3';

  protected readonly form = inject(FormContext);
  private readonly runner = inject(ArchButtonRunner);
  private readonly addons = inject(InstalledAddons);
  private readonly settingsWidgets = (inject(RegistryTokens.settingsWidgets, { optional: true }) ?? []).flat();
  private readonly host = inject(ArchButtonHost);
  private readonly formatter = inject(FieldFormatter);
  readonly node = input.required<ArchNode>();
  readonly revealed = input(false);

  protected readonly element = computed(() => {
    const node = this.node();
    return ArchElementReader.isElement(node) ? node : null;
  });
  protected readonly text = computed(() => {
    const node = this.node();
    return ArchElementReader.isElement(node) ? '' : node.text;
  });
  protected readonly invisible = computed(() =>
    ExpressionEvaluator.evaluateModifier(this.element()?.attrs['invisible'], this.form.state.values()),
  );
  private readonly field = computed(() => this.form.fields()[this.element()?.attrs['name'] ?? '']);
  protected readonly isReadonly = computed(() => Boolean(this.field()?.readonly));
  protected readonly readonlyText = computed(() => {
    const field = this.field();
    if (!field?.readonly) {
      return null;
    }
    const element = this.element();
    if (!element) {
      return null;
    }
    const values = this.form.state.values();
    return (
      this.formatter.format(values[element.attrs['name'] ?? ''], FieldPresentation.of(element, field), values) || null
    );
  });
  protected readonly textClasses = computed(() => {
    const element = this.element();
    const reader = element ? new ArchElementReader(element) : null;
    return [reader?.hasClass('fw-bold') ? 'font-semibold' : '', reader?.hasClass('text-muted') ? 'text-muted' : '']
      .filter(Boolean)
      .join(' ');
  });
  protected readonly containerClasses = computed(() => {
    const element = this.element();
    if (element?.tag !== 'div') {
      return 'contents';
    }
    return new ArchElementReader(element).hasClass('row') ? SettingsNode.rowClasses : 'block';
  });
  protected readonly settingsWidget = computed(() => {
    const name = this.element()?.attrs['name'];
    return this.addons.filter(this.settingsWidgets).findLast((definition) => definition.name === name) ?? null;
  });
  protected readonly label = computed(() => this.element()?.attrs['string'] ?? this.element()?.attrs['name'] ?? '');
  protected readonly labelText = computed(() => {
    const element = this.element();
    return element?.attrs['string'] ?? this.form.fields()[element?.attrs['for'] ?? '']?.string ?? '';
  });
  protected readonly labelFor = computed(() => `${this.form.idPrefix()}${this.element()?.attrs['for'] ?? ''}`);
  protected readonly isLink = computed(() => {
    const element = this.element();
    const reader = element ? new ArchElementReader(element) : null;
    return reader !== null && (reader.hasClass('btn-link') || reader.hasClass('oe_link'));
  });

  protected run(): void {
    const element = this.element();
    if (element) {
      void this.runner.run(element, this.form.state.values(), this.host);
    }
  }
}
