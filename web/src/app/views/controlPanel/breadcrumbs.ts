import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';

export interface Breadcrumb {
  label: string;
  url: string | null;
}

/**
 * Odoo 20's breadcrumbs: parent links on a small line, then the current screen in normal weight (larger when it has no
 * parents), followed by projected controls (the actions menu).
 */
@Component({
  selector: 'crisol-breadcrumbs',
  imports: [RouterLink, TranslocoPipe],
  template: `
    <nav class="flex min-w-0 flex-col leading-tight" [attr.aria-label]="'shell.breadcrumbs' | transloco">
      @if (parents().length > 0) {
        <ol class="flex min-w-0 items-center gap-1 text-sm">
          @for (crumb of parents(); track $index) {
            <li class="truncate">
              @if (crumb.url; as url) {
                <a class="text-accent hover:underline" [routerLink]="url">{{ crumb.label }}</a>
              } @else {
                <span class="text-muted">{{ crumb.label }}</span>
              }
            </li>
            @if (!$last) {
              <li class="text-subtle" aria-hidden="true">/</li>
            }
          }
        </ol>
      }
      <div class="flex min-w-0 items-center gap-1.5">
        <h1 class="truncate" [class]="parents().length > 0 ? 'text-base' : 'text-lg'" aria-current="page">
          {{ current()?.label }}
        </h1>
        <ng-content />
      </div>
    </nav>
  `,
  host: { class: 'flex min-w-0' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class Breadcrumbs {
  readonly crumbs = input.required<Breadcrumb[]>();
  protected readonly parents = computed(() => this.crumbs().slice(0, -1));
  protected readonly current = computed(() => this.crumbs().at(-1));
}
