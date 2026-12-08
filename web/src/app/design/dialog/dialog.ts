import { DialogRef } from '@angular/cdk/dialog';
import { ChangeDetectionStrategy, Component, computed, inject, input, output } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import { IconButton } from '../iconButton/iconButton';

export type DialogSize = 'sm' | 'md' | 'lg' | 'xl' | 'select';

/**
 * The frame of every modal opened with `DialogService`: a header with the title and the ×, the body and a footer of
 * actions, the primary one first on the left. 460 (`sm`, a confirmation), 760, 920, 1140 or 1000 (`select`) pixels
 * wide, never taller than the screen less 96 pixels. The × closes the dialog unless `closeOnDismiss` is off, in
 * which case the host decides on `dismissed` (a form with changes). `flush` leaves the body without padding.
 */
@Component({
  selector: 'crisol-dialog',
  imports: [IconButton, TranslocoPipe],
  template: `
    <header class="flex shrink-0 items-center gap-3 border-b border-line py-3.5 pr-4 pl-6">
      <h2 class="min-w-0 flex-1 truncate text-lg font-medium tracking-[-0.01em]" [id]="titleId()">{{ title() }}</h2>
      <button
        crisol-icon-button
        type="button"
        icon="close"
        [label]="'common.close' | transloco"
        (click)="dismiss()"
      ></button>
    </header>
    <div class="min-h-0 flex-1 overflow-auto leading-[1.55]" [class]="flush() ? '' : 'px-6 py-5'">
      <ng-content />
    </div>
    <footer class="flex shrink-0 flex-wrap gap-2 rounded-b-lg border-t border-line bg-surface px-6 py-3 empty:hidden">
      <ng-content select="[dialogActions]" />
    </footer>
  `,
  host: { '[class]': 'classes()' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Dialog {
  private static readonly sizeClasses: Record<DialogSize, string> = {
    sm: 'dialog-sm',
    md: 'dialog-md',
    lg: 'dialog-lg',
    xl: 'dialog-xl',
    select: 'dialog-select max-h-[90vh]!',
  };

  private readonly dialogRef = inject(DialogRef, { optional: true });
  readonly title = input.required<string>();
  readonly titleId = input<string | null>(null);
  readonly size = input<DialogSize>('md');
  readonly flush = input(false);
  readonly closeOnDismiss = input(true);
  readonly dismissed = output();

  protected readonly classes = computed(
    () =>
      'flex max-h-[calc(100vh-96px)] animate-dialog-in flex-col rounded-lg bg-surface text-base text-ink ' +
      `shadow-dialog ${Dialog.sizeClasses[this.size()]}`,
  );

  protected dismiss(): void {
    this.dismissed.emit();
    if (this.closeOnDismiss()) {
      this.dialogRef?.close();
    }
  }
}
