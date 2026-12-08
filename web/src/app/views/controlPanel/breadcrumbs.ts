import { ChangeDetectionStrategy, Component, computed, input } from '@angular/core';
import { RouterLink } from '@angular/router';
import { TranslocoPipe } from '@jsverse/transloco';

export interface Breadcrumb {
  label: string;
  url: string | null;
}

/**
 * The breadcrumbs: the screens before on a small line of accent links split by «/», then the current one (17 pixels
 * alone, 15 under its parents), followed by projected controls (the ⋮ actions menu).
 */
@Component({
  selector: 'crisol-breadcrumbs',
  imports: [RouterLink, TranslocoPipe],
  template: `
    <nav class="flex min-w-0 flex-col justify-center leading-[1.2]" [attr.aria-label]="'shell.breadcrumbs' | transloco">
      @if (parents().length > 0) {
        <ol class="flex min-w-0 items-center gap-1 overflow-hidden text-sm whitespace-nowrap">
          @for (crumb of parents(); track $index) {
            <li class="max-w-55 truncate">
              @if (crumb.url; as url) {
                <a
                  class="text-accent hover:text-accent-hover hover:underline hover:underline-offset-2"
                  [routerLink]="url"
                  >{{ crumb.label }}</a
                >
              } @else {
                <span class="text-muted">{{ crumb.label }}</span>
              }
            </li>
            @if (!$last) {
              <li class="text-sm text-subtle" aria-hidden="true">/</li>
            }
          }
        </ol>
      }
      <div class="flex min-w-0 items-center gap-1">
        <h1
          class="truncate font-normal"
          [class]="parents().length > 0 ? 'max-w-80 text-[15px]' : 'text-[17px] tracking-[-0.01em]'"
          aria-current="page"
        >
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
