import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { ArchButtonRunner } from '../../../core/actions/archButtonRunner';
import { ArchButtonHost } from '../../../core/actions/archButtonHost';
import { ArchElementReader } from '../../../core/arch/archElementReader';
import type { ArchElement } from '../../../core/api/types/archElement';
import { Button } from '../../../design/button/button';
import type { IconName } from '../../../design/icon/iconSet';
import { FontAwesomeIcon } from '../../../design/icon/fontAwesomeIcon';
import { IconButton } from '../../../design/iconButton/iconButton';
import { FormContext } from '../host/formContext';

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
        [variant]="highlighted() ? 'primary' : 'secondary'"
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
  protected readonly form = inject(FormContext);
  private readonly runner = inject(ArchButtonRunner);
  private readonly host = inject(ArchButtonHost);
  readonly node = input.required<ArchElement>();
  protected readonly icon = computed<IconName | null>(() => {
    if (this.node().attrs['string'] !== undefined) {
      return null;
    }
    return FontAwesomeIcon.of(new ArchElementReader(this.node()).classes());
  });
  protected readonly highlighted = computed(() => new ArchElementReader(this.node()).isHighlighted());

  protected run(): void {
    void this.runner.run(this.node(), this.form.state.values(), this.host);
  }
}
