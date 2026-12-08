import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { ArchButtonRunner } from '../../../core/actions/archButtonRunner';
import { ArchButtonHost } from '../../../core/actions/archButtonHost';
import { ArchElementReader } from '../../../core/arch/archElementReader';
import type { ArchElement } from '../../../core/api/types/viewArch';
import { Button } from '../../../design/button/button';
import type { IconName } from '../../../design/icon/iconSet';
import { IconButton } from '../../../design/iconButton/iconButton';
import { FormContext } from '../host/formContext';

/**
 * A `<button>` of a form, run by `ArchButtonRunner` on the form's host: `type="object"` saves the record if needed,
 * then calls the method with its `context` (Odoo's `context="{'password': password}"`); `type="action"` opens the
 * window action the server put in `name` (Odoo's `%(module.action)d`). A button with only a Font Awesome icon (`class="fa fa-globe"`) shows the
 * matching Lucide icon, titled by its `title`.
 */
@Component({
  selector: 'crisol-button-node',
  imports: [Button, IconButton],
  template: `
    @if (icon(); as icon) {
      <button
        crisol-icon-button
        type="button"
        variant="accent"
        size="sm"
        [icon]="icon"
        [iconSize]="16"
        [label]="node().attrs['title'] ?? node().attrs['aria-label'] ?? ''"
        [disabled]="form.busy()"
        (click)="run()"
      ></button>
    } @else {
      <button
        crisol-button
        type="button"
        [variant]="highlighted() ? 'primary' : 'soft'"
        [disabled]="form.busy()"
        (click)="run()"
      >
        {{ node().attrs['string'] ?? node().attrs['name'] }}
      </button>
    }
  `,
  host: { class: 'contents' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ButtonNode {
  /** The Font Awesome classes of Odoo's archs and the Lucide icon drawn for each. */
  private static readonly fontAwesomeIcons: Readonly<Record<string, IconName>> = { 'fa-globe': 'globe' };

  protected readonly form = inject(FormContext);
  private readonly runner = inject(ArchButtonRunner);
  private readonly host = inject(ArchButtonHost);
  readonly node = input.required<ArchElement>();
  protected readonly icon = computed<IconName | null>(() => {
    if (this.node().attrs['string'] !== undefined) {
      return null;
    }
    const classes = new ArchElementReader(this.node()).classes();
    return classes.map((name) => ButtonNode.fontAwesomeIcons[name]).find((name) => name !== undefined) ?? null;
  });
  protected readonly highlighted = computed(() => new ArchElementReader(this.node()).isHighlighted());

  protected run(): void {
    void this.runner.run(this.node(), this.form.state.values(), this.host);
  }
}
