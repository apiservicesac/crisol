import { NgTemplateOutlet } from '@angular/common';
import { ChangeDetectionStrategy, Component, TemplateRef, computed, inject, input } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import type { ArchElement } from '../../core/api/types/viewArch';
import { ExpressionEvaluator } from '../../core/arch/expressions/expressionEvaluator';
import { Checkbox } from '../../design/checkbox/checkbox';
import { Icon } from '../../design/icon/icon';
import { Tooltip } from '../../design/tooltip/tooltip';
import { FormContext } from '../form/host/formContext';
import { ArchElementReader } from '../../core/arch/archElementReader';
import { HighlightText } from './highlightText';
import { SettingsArchReader } from './settingsArchReader';
import { SettingsContext } from './settingsContext';

/**
 * `<setting string help documentation company_dependent>`: the checkbox of its boolean field on the left, then
 * its title, help and content; hidden while the search box finds nothing in it.
 */
@Component({
  selector: 'crisol-searchable-setting',
  imports: [Checkbox, HighlightText, Icon, NgTemplateOutlet, Tooltip, TranslocoPipe],
  templateUrl: './searchableSetting.html',
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SearchableSetting {
  private readonly form = inject(FormContext);
  private readonly context = inject(SettingsContext);
  readonly node = input.required<ArchElement>();
  readonly childTemplate = input.required<TemplateRef<unknown>>();
  /** Shown whatever the search, because its block matched by title. */
  readonly revealed = input(false);

  protected readonly header = computed(() => SettingsArchReader.headerField(this.node(), this.form.fields()));
  protected readonly title = computed(() => {
    const header = this.header();
    const label = header ? this.form.fields()[header.attrs['name'] ?? '']?.string : undefined;
    return this.node().attrs['string'] ?? label ?? '';
  });
  protected readonly body = computed(() =>
    ArchElementReader.children(this.node()).filter((child) => child !== this.header()),
  );
  protected readonly checked = computed(() => this.form.state.values()[this.header()?.attrs['name'] ?? ''] === true);
  protected readonly headerReadonly = computed(() => {
    const header = this.header();
    const field = header ? this.form.fields()[header.attrs['name'] ?? ''] : undefined;
    return (
      Boolean(field?.readonly) ||
      ExpressionEvaluator.evaluateModifier(header?.attrs['readonly'], this.form.state.values())
    );
  });
  protected readonly companyDependent = computed(() => new ArchElementReader(this.node()).isTrue('company_dependent'));
  protected readonly documentation = computed(() => {
    const url = this.node().attrs['documentation'] ?? '';
    return /^https?:\/\//.test(url) ? url : null;
  });
  protected readonly visible = computed(
    () =>
      !ExpressionEvaluator.evaluateModifier(this.node().attrs['invisible'], this.form.state.values()) &&
      (this.revealed() || SettingsArchReader.settingMatches(this.node(), this.form.fields(), this.context.query())),
  );

  /** The header checkbox; the server's onchange runs when one watches it (Enforce two-factor authentication). */
  protected toggle(checked: boolean): void {
    const name = this.header()?.attrs['name'];
    if (name) {
      this.form.state.setValue(name, checked);
      void this.form.fieldChanged(name);
    }
  }
}
