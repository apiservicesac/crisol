import { ChangeDetectionStrategy, Component, computed, inject, input, output, signal } from '@angular/core';
import { ScreenTrail } from '../../core/router/screenTrail';
import { RecordButtonHost } from '../../core/actions/recordButtonHost';
import { ArchButtonRunner } from '../../core/actions/archButtonRunner';
import { FieldPresentation } from '../../core/format/fieldPresentation';
import { FieldWidgetName } from '../../core/registry/fieldWidgetName';
import { RecordMutations } from '../../core/data/recordMutations';
import type { ArchElement } from '../../core/api/types/archElement';
import { ExpressionEvaluator } from '../../core/arch/expressions/expressionEvaluator';
import { Button } from '../../design/button/button';
import { ContentUrls } from '../../core/api/contentUrls';
import { ServerJson } from '../../core/api/serverJson';
import type { FieldDescription } from '../../core/api/types/fieldDescription';
import type { ServerRecord } from '../../core/api/types/serverRecord';
import { FieldFormatter } from '../../core/format/fieldFormatter';
import { Avatar } from '../../design/avatar/avatar';
import { Badge } from '../../design/badge/badge';
import { PriorityStars } from '../../design/priorityStars/priorityStars';
import { Icon } from '../../design/icon/icon';
import { MimetypeIcon } from '../../design/icon/mimetypeIcon';
import { ArchElementReader } from '../../core/arch/archElementReader';
import { DecorationTone } from '../shared/decorationTone';
import { RelatedTags } from '../shared/relatedTags';
import { CompanyRecord } from '../shared/companyRecord';

export interface CardField {
  name: string;
  field: FieldDescription;
  widget: string | null;
  invisible?: string | undefined;
  colorField?: string | null;
  presentation: FieldPresentation;
  node: ArchElement;
}

@Component({
  selector: 'crisol-kanban-card',
  imports: [Avatar, Badge, Button, Icon, PriorityStars, RelatedTags],
  templateUrl: './kanbanCard.html',
  host: {
    class:
      'flex h-full flex-col overflow-hidden rounded-lg border border-line bg-surface transition-[border-color,box-shadow] ' +
      'duration-150 ease-out hover:border-line-strong hover:shadow-float',
    '[class]': "compact() ? 'px-3 py-2.5' : 'p-3'",
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class KanbanCard {
  private static readonly hrefField = /^record\.(\w+)\.raw_value$/;

  private readonly formatter = inject(FieldFormatter);
  private readonly contentUrls = inject(ContentUrls);
  readonly model = input.required<string>();
  readonly record = input.required<ServerRecord>();
  protected readonly company = computed(() => CompanyRecord.is(this.record()));
  readonly fields = input.required<CardField[]>();
  readonly buttons = input<ArchElement[]>([]);
  readonly compact = input(false);
  readonly opened = output();

  private readonly runner = inject(ArchButtonRunner);
  private readonly screenTrail = inject(ScreenTrail);
  private readonly buttonHost = new RecordButtonHost(
    inject(RecordMutations),
    () => this.model(),
    () => this.record().id,
    () => this.screenTrail.entries(),
    () => {
      this.opened.emit();
    },
  );
  protected readonly shownFields = computed(() =>
    this.fields().filter((cardField) => !ExpressionEvaluator.evaluateModifier(cardField.invisible, this.record())),
  );
  protected readonly busy = signal(false);
  readonly openable = input(true);
  protected readonly visibleButtons = computed(() =>
    this.buttons().filter(
      (button) =>
        !ExpressionEvaluator.evaluateModifier(button.attrs['invisible'], this.record()) &&
        (button.tag !== 'a' || button.attrs['type'] === 'open' || this.linkOf(button) !== null),
    ),
  );

  protected readonly texts = computed(() =>
    this.shownFields().map((cardField) => ({
      ...cardField,
      text: this.formatter.format(this.record()[cardField.name], cardField.presentation, this.record()),
    })),
  );
  protected readonly titleField = computed(
    () =>
      this.texts().find(
        (entry) =>
          entry.field.type !== 'image' &&
          entry.widget !== FieldWidgetName.ImageMimetype &&
          entry.widget !== FieldWidgetName.AppIcon,
      ) ?? null,
  );
  protected readonly title = computed(() => {
    const displayName = this.record()['display_name'];
    return this.titleField()?.text || (typeof displayName === 'string' ? displayName : `#${this.record().id}`);
  });
  private readonly imageField = computed(
    () => this.fields().find((cardField) => cardField.field.type === 'image')?.name ?? null,
  );
  protected readonly hasPortrait = computed(() => this.imageField() !== null);
  protected readonly layoutClasses = computed(() => {
    if (this.hasPortrait()) {
      return this.compact() ? 'grid-cols-[44px_minmax(0,1fr)] gap-x-3' : 'grid-cols-[64px_minmax(0,1fr)] gap-x-3.5';
    }
    return this.typeIcon() ? 'grid-cols-[44px_minmax(0,1fr)] gap-x-3.5' : 'grid-cols-1';
  });
  protected readonly imageUrl = computed(() =>
    this.contentUrls.recordImage(this.model(), this.record(), this.imageField()),
  );
  protected readonly typeIcon = computed(() => {
    const mimetypeField = this.fields().find((cardField) => cardField.widget === FieldWidgetName.ImageMimetype);
    const mimetype = mimetypeField ? this.record()[mimetypeField.name] : null;
    return typeof mimetype === 'string' ? MimetypeIcon.mimetypeIcon(mimetype) : null;
  });
  protected readonly lines = computed(() =>
    this.texts()
      .filter(
        (entry) =>
          entry.name !== this.titleField()?.name &&
          entry.text !== '' &&
          entry.widget !== FieldWidgetName.Badge &&
          entry.widget !== FieldWidgetName.Priority &&
          entry.widget !== FieldWidgetName.ImageMimetype &&
          entry.widget !== FieldWidgetName.AppIcon &&
          !KanbanCard.isRelationList(entry.field),
      )
      .map((entry) => ({ name: entry.name, text: entry.text })),
  );
  protected readonly tagFields = computed(() =>
    this.shownFields().flatMap((cardField) => {
      const ids = ServerJson.relationIds(this.record()[cardField.name]);
      return cardField.widget === FieldWidgetName.Many2manyTags &&
        cardField.field.type === 'many2many' &&
        ids.length > 0
        ? [{ ...cardField, ids }]
        : [];
    }),
  );
  protected readonly badges = computed(() =>
    this.texts()
      .filter((entry) => entry.widget === FieldWidgetName.Badge && entry.text !== '')
      .map((entry) => ({ text: entry.text, tone: DecorationTone.of(entry.node, this.record()) })),
  );

  protected readonly priorities = computed(() =>
    this.shownFields()
      .filter((cardField) => cardField.widget === FieldWidgetName.Priority)
      .map((cardField) => {
        const selection = cardField.field.selection ?? [];
        return {
          name: cardField.name,
          labels: selection.slice(1).map(([, label]) => label),
          level: Math.max(
            selection.findIndex(([value]) => value === this.record()[cardField.name]),
            0,
          ),
        };
      }),
  );

  protected highlighted(button: ArchElement): boolean {
    return new ArchElementReader(button).isHighlighted();
  }

  protected labelOf(button: ArchElement): string {
    return button.attrs['string'] ?? (ArchElementReader.text(button) || (button.attrs['name'] ?? ''));
  }

  protected linkOf(button: ArchElement): string | null {
    const fieldName = KanbanCard.hrefField.exec(button.attrs['t-att-href'] ?? '')?.[1];
    const url = fieldName ? this.record()[fieldName] : null;
    return button.tag === 'a' && typeof url === 'string' && url !== '' ? url : null;
  }

  protected async press(button: ArchElement): Promise<void> {
    this.busy.set(true);
    try {
      await this.runner.run(button, this.record(), this.buttonHost);
    } finally {
      this.busy.set(false);
    }
  }

  private static isRelationList(field: FieldDescription): boolean {
    return field.type === 'one2many' || field.type === 'many2many';
  }
}
