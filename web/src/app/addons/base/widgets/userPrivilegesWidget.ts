import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { Skeleton } from '../../../design/skeleton/skeleton';
import { Checkbox } from '../../../design/checkbox/checkbox';
import { TranslocoPipe } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { PermissionApi } from '../../../core/api/permissionApi';
import type { Privilege } from '../../../core/api/types/privilegeCatalog';
import { Combobox } from '../../../design/combobox/combobox';
import type { ComboboxOption } from '../../../design/combobox/comboboxItems';
import { FieldWidget } from '../../../views/form/widgets/fieldWidget';
import { ScreenLoads } from '../../../views/shared/screenLoads';

/**
 * The groups of a user as Odoo 19's user form shows them: one line per privilege of each application, whose
 * options are the privilege's groups, plus the groups outside any privilege as checkboxes. The value stays the
 * `group_ids` list.
 */
@Component({
  selector: 'crisol-user-privileges-widget',
  imports: [Skeleton, Checkbox, Combobox, TranslocoPipe],
  templateUrl: './userPrivilegesWidget.html',
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class UserPrivilegesWidget extends FieldWidget {
  private readonly permissionApi = inject(PermissionApi);
  private readonly catalogQuery = injectQuery(() => this.permissionApi.privilegesQuery());
  protected readonly loading = computed(() => this.catalogQuery.isPending());

  constructor() {
    super();
    ScreenLoads.holdWhile(computed(() => this.catalogQuery.isLoading()));
  }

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

  protected options(privilege: Privilege): ComboboxOption[] {
    return privilege.groups.map((group) => ({ key: String(group.id), label: group.name }));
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
