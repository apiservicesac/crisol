import { ChangeDetectionStrategy, Component, computed, inject, input } from '@angular/core';
import { injectQuery } from '@tanstack/angular-query';
import { RelatedTagsLoader } from '../../core/data/relatedTagsLoader';
import { Tag } from '../../design/tag/tag';
import { ScreenLoads } from './screenLoads';

@Component({
  selector: 'crisol-related-tags',
  imports: [Tag],
  template: `
    @for (tag of tags(); track tag.id) {
      <crisol-tag [color]="tag.color">{{ tag.name }}</crisol-tag>
    }
  `,
  host: {
    class: 'flex min-w-0 items-center gap-1',
    '[class]': "singleLine() ? 'flex-nowrap overflow-hidden' : 'flex-wrap'",
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class RelatedTags {
  private readonly loader = inject(RelatedTagsLoader);
  readonly relation = input.required<string>();
  readonly ids = input.required<readonly number[]>();
  readonly colorField = input<string | null>(null);
  readonly singleLine = input(false);

  private readonly query = injectQuery(() => ({
    ...this.loader.tagsQuery(this.relation(), this.ids(), this.colorField()),
    enabled: this.ids().length > 0,
  }));

  constructor() {
    ScreenLoads.holdWhile(computed(() => this.query.isLoading()));
  }
  protected readonly tags = computed(
    () => this.query.data() ?? this.ids().map((id) => ({ id, name: `#${id.toString()}`, color: 0 })),
  );
}
