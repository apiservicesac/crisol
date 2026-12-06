import { ChangeDetectionStrategy, Component, computed, effect, inject, input } from '@angular/core';
import { Tag } from '../../design/tag/tag';
import { RelatedTagsStore } from './relatedTagsStore';

/** Odoo's `many2many_tags` outside forms (list cells, kanban cards): the records' names as chips in their colors. */
@Component({
  selector: 'crisol-related-tags',
  imports: [Tag],
  template: `
    @for (tag of tags(); track tag.id) {
      <crisol-tag [color]="tag.color">{{ tag.name }}</crisol-tag>
    }
  `,
  host: { class: 'flex min-w-0 flex-wrap items-center gap-1' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class RelatedTags {
  private readonly store = inject(RelatedTagsStore);
  readonly relation = input.required<string>();
  readonly ids = input.required<readonly number[]>();
  /** The arch's `options="{'color_field': 'color'}"`: the field of the related model holding the color index. */
  readonly colorField = input<string | null>(null);

  protected readonly tags = computed(() => this.store.tags(this.relation(), this.ids(), this.colorField()));

  constructor() {
    effect(() => {
      this.store.request(this.relation(), this.ids(), this.colorField());
    });
  }
}
