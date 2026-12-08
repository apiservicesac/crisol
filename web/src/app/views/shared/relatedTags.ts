import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { injectQuery } from '@tanstack/angular-query';
import { RelatedTagsLoader } from '../../core/data/relatedTagsLoader';
import { Tag } from '../../design/tag/tag';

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
  private readonly loader = inject(RelatedTagsLoader);
  readonly relation = input.required<string>();
  readonly ids = input.required<readonly number[]>();
  /** The arch's `options="{'color_field': 'color'}"`: the field of the related model holding the color index. */
  readonly colorField = input<string | null>(null);

  private readonly query = injectQuery(() => ({
    ...this.loader.tagsQuery(this.relation(), this.ids(), this.colorField()),
    enabled: this.ids().length > 0,
  }));
  /** Unread tags show their id until the read answers. */
  protected readonly tags = computed(
    () => this.query.data() ?? this.ids().map((id) => ({ id, name: `#${id.toString()}`, color: 0 })),
  );
}
