import { ChangeDetectionStrategy, Component, computed, effect, inject, signal } from '@angular/core';
import { TranslocoPipe } from '@jsverse/transloco';
import type { SessionCompany } from '../core/api/types/sessionInfo';
import { ActiveCompaniesStore } from '../core/session/activeCompaniesStore';
import { SessionStore } from '../core/session/sessionStore';
import { Checkbox } from '../design/checkbox/checkbox';
import { NavEntry } from '../design/navEntry/navEntry';
import { Popover } from '../design/popover/popover';

interface CompanyBranch {
  company: SessionCompany;
  depth: number;
}

@Component({
  selector: 'crisol-company-switcher',
  imports: [Checkbox, NavEntry, Popover, TranslocoPipe],
  template: `
    @if (sessionStore.company(); as current) {
      @if (tree().length > 1) {
        <div class="relative max-lg:hidden">
          <button
            crisol-nav-entry
            type="button"
            [expandable]="true"
            [active]="open()"
            [attr.aria-label]="'companies.switch' | transloco"
            (click)="toggle()"
          >
            {{ current.name }}
          </button>
          <crisol-popover align="end" width="min-w-72" [label]="'companies.title' | transloco" [(open)]="open">
            <p class="m-0 px-3.5 pt-2.5 pb-1 text-sm font-medium text-muted">{{ 'companies.title' | transloco }}</p>
            @for (branch of tree(); track branch.company.id) {
              <div
                class="flex h-8.5 items-center gap-2.5 pr-3.5 hover:bg-hover"
                [style.padding-left.px]="14 + branch.depth * 22"
              >
                <crisol-checkbox
                  [checked]="chosen().includes(branch.company.id)"
                  [label]="branch.company.name"
                  (checkedChange)="include(branch.company.id, $event)"
                />
                <button
                  type="button"
                  class="min-w-0 flex-1 truncate text-left"
                  [class.font-medium]="branch.company.id === chosen()[0]"
                  [class.text-accent]="branch.company.id === chosen()[0]"
                  (click)="switchTo(branch.company.id)"
                >
                  {{ branch.company.name }}
                </button>
                @if (branch.company.id === chosen()[0]) {
                  <span class="text-xs text-subtle">{{ 'companies.current' | transloco }}</span>
                }
              </div>
            }
            <div class="my-1 border-t border-line"></div>
            <p class="m-0 px-3.5 pb-2.5 text-xs text-muted">{{ 'companies.help' | transloco }}</p>
          </crisol-popover>
        </div>
      } @else {
        <span class="flex h-7.5 items-center px-2.25 whitespace-nowrap max-lg:hidden">{{ current.name }}</span>
      }
    }
  `,
  host: { class: 'contents' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class CompanySwitcher {
  protected readonly sessionStore = inject(SessionStore);
  private readonly activeCompanies = inject(ActiveCompaniesStore);

  protected readonly open = signal(false);
  protected readonly chosen = signal<readonly number[]>([]);
  protected readonly tree = computed(() => CompanySwitcher.branches(this.sessionStore.companies()));

  constructor() {
    effect(() => {
      if (!this.open()) {
        this.apply();
      }
    });
  }

  protected toggle(): void {
    if (!this.open()) {
      this.chosen.set(this.sessionStore.activeCompanyIds());
    }
    this.open.set(!this.open());
  }

  protected switchTo(id: number): void {
    this.chosen.set([id, ...this.chosen().filter((chosen) => chosen !== id)]);
    this.open.set(false);
  }

  protected include(id: number, included: boolean): void {
    const others = this.chosen().filter((chosen) => chosen !== id);
    if (included) {
      this.chosen.set([...others, id]);
    } else if (others.length > 0) {
      this.chosen.set(others);
    }
  }

  private apply(): void {
    const chosen = this.chosen();
    const active = this.sessionStore.activeCompanyIds();
    if (chosen.length === 0 || CompanySwitcher.same(chosen, active)) {
      return;
    }
    this.activeCompanies.choose(chosen);
    window.location.reload();
  }

  private static same(left: readonly number[], right: readonly number[]): boolean {
    return left.length === right.length && left.every((id, index) => right[index] === id);
  }

  private static branches(companies: readonly SessionCompany[]): CompanyBranch[] {
    const known = new Set(companies.map((company) => company.id));
    const branches: CompanyBranch[] = [];
    const visit = (parent: number | null, depth: number): void => {
      for (const company of companies) {
        const root = company.parent_id === null || !known.has(company.parent_id);
        if ((parent === null && root) || (parent !== null && company.parent_id === parent)) {
          branches.push({ company, depth });
          visit(company.id, depth + 1);
        }
      }
    };
    visit(null, 0);
    return branches;
  }
}
