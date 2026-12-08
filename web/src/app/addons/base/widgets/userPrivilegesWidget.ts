import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { Checkbox } from '../../../design/checkbox/checkbox';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { PermissionApi } from '../../../core/api/permissionApi';
import type { Privilege } from '../../../core/api/types/privilegeCatalog';
import { Select, type SelectOption } from '../../../design/select/select';
import { FieldWidget } from '../../../views/form/widgets/fieldWidget';

/**
 * The groups of a user as Odoo 19's user form shows them: one line per privilege of each application, whose
 * options are the privilege's groups, plus the groups outside any privilege as checkboxes. The value stays the
 * `group_ids` list.
 */
@Component({
  selector: 'crisol-user-privileges-widget',
  imports: [Checkbox, Select, TranslocoPipe],
  template: `
    @for (category of catalog()?.categories ?? []; track category.id) {
      <section class="mb-4">
        <h3 class="mb-1 border-b border-line pb-1 text-sm font-semibold tracking-wide text-muted uppercase">
          {{ category.name }}
        </h3>
        @for (privilege of category.privileges; track privilege.id) {
          <div class="grid items-center gap-1 py-1 md:grid-cols-[200px_minmax(0,320px)]">
            <span class="text-ui text-ink" [attr.title]="privilege.description || null">{{ privilege.name }}</span>
            @if (readonly()) {
              <span class="text-ui">{{ chosenName(privilege) || '—' }}</span>
            } @else {
              <crisol-select
                [inline]="true"
                [options]="options(privilege)"
                [value]="chosen(privilege)"
                [placeholder]="privilege.placeholder || ('privileges.none' | transloco)"
                [dirty]="changed()"
                [ariaLabel]="privilege.name"
                (valueChange)="choose(privilege, $event)"
              />
            }
          </div>
        }
      </section>
    }
    @if ((catalog()?.other_groups ?? []).length > 0) {
      <section>
        <h3 class="mb-1 border-b border-line pb-1 text-sm font-semibold tracking-wide text-muted uppercase">
          {{ 'privileges.otherGroups' | transloco }}
        </h3>
        <div class="grid gap-1 py-1 md:grid-cols-2">
          @for (group of catalog()?.other_groups ?? []; track group.id) {
            <span class="flex items-center gap-2 text-ui text-ink">
              <crisol-checkbox
                [inputId]="'other-group-' + group.id"
                [checked]="ids().includes(group.id)"
                [disabled]="readonly()"
                (checkedChange)="toggle(group.id)"
              />
              <label [for]="'other-group-' + group.id">{{ group.name }}</label>
            </span>
          }
        </div>
      </section>
    }
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class UserPrivilegesWidget extends FieldWidget {
  private readonly permissionApi = inject(PermissionApi);
  private readonly catalogQuery = injectQuery(() => this.permissionApi.privilegesQuery());

  protected readonly catalog = computed(() => this.catalogQuery.data() ?? null);
  protected readonly ids = computed<number[]>(() => {
    const value = this.value();
    const ids: number[] = [];
    if (Array.isArray(value)) {
      for (const id of value) {
        if (typeof id === 'number') {
          ids.push(id);
        }
      }
    }
    return ids;
  });

  protected options(privilege: Privilege): SelectOption[] {
    return privilege.groups.map((group) => ({ value: String(group.id), label: group.name }));
  }

  /** The highest group of the privilege the user has, as Odoo shows it. */
  protected chosen(privilege: Privilege): string {
    const highest = [...privilege.groups].reverse().find((group) => this.ids().includes(group.id));
    return highest ? String(highest.id) : '';
  }

  protected chosenName(privilege: Privilege): string {
    return privilege.groups.find((group) => String(group.id) === this.chosen(privilege))?.name ?? '';
  }

  protected choose(privilege: Privilege, groupId: string): void {
    const own = new Set(privilege.groups.map((group) => group.id));
    const kept = this.ids().filter((id) => !own.has(id));
    const chosen = Number(groupId);
    this.setValue(Number.isInteger(chosen) && chosen > 0 ? [...kept, chosen] : kept);
  }

  protected toggle(groupId: number): void {
    this.setValue(this.ids().includes(groupId) ? this.ids().filter((id) => id !== groupId) : [...this.ids(), groupId]);
  }
}
