import { ChangeDetectionStrategy, Component, computed, inject } from '@angular/core';
import { ArchElementReader } from '../../../core/arch/archElementReader';
import { CollectionController } from '../../../views/collection/collectionController';
import { ActivityView } from './activityView';

@Component({
  selector: 'crisol-activity-collection-view',
  imports: [ActivityView],
  template: `
    <crisol-activity-view
      [model]="collection.model()"
      [records]="collection.records()"
      [titleField]="titleField()"
      [subtitleField]="subtitleField()"
      [stale]="collection.recordsQuery.isPlaceholderData()"
      (opened)="collection.openRecord($event)"
    />
  `,
  host: { class: 'block' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class ActivityCollectionView {
  protected readonly collection = inject(CollectionController);
  private readonly archFields = computed(() => {
    const arch = this.collection.viewArch();
    const fields = this.collection.fields();
    return arch
      ? ArchElementReader.fields(arch)
          .map((field) => field.attrs['name'])
          .filter((name): name is string => name !== undefined && fields[name] !== undefined)
      : [];
  });
  protected readonly titleField = computed(() => this.archFields()[0] ?? null);
  protected readonly subtitleField = computed(() => this.archFields()[1] ?? null);
}
