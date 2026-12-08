import { ChangeDetectionStrategy, Component, computed, inject, input, output, signal } from '@angular/core';
import { ScreenTrail } from '../../core/router/screenTrail';
import { RecordButtonHost } from '../../core/actions/recordButtonHost';
import { ArchButtonRunner } from '../../core/actions/archButtonRunner';
import { FieldPresentation } from '../../core/format/fieldPresentation';
import { FieldWidgetName } from '../../core/registry/fieldWidgetName';
import { RecordMutations } from '../../core/data/recordMutations';
import type { ArchElement } from '../../core/api/types/viewArch';
import { ExpressionEvaluator } from '../../core/arch/expressions/expressionEvaluator';
import { Button } from '../../design/button/button';
import { ContentUrls } from '../../core/api/contentUrls';
import { ServerJson } from '../../core/api/serverJson';
import type { FieldDescription } from '../../core/api/types/fieldDescription';
import type { ServerRecord } from '../../core/api/types/recordValues';
import { FieldFormatter } from '../../core/format/fieldFormatter';
import { Avatar } from '../../design/avatar/avatar';
import { Badge } from '../../design/badge/badge';
import { PriorityStars } from '../../design/priorityStars/priorityStars';
import { Icon } from '../../design/icon/icon';
import { MimetypeIcon } from '../../design/icon/mimetypeIcon';
import { ArchElementReader } from '../../core/arch/archElementReader';
import { DecorationTone } from '../shared/decorationTone';
import { RelatedTags } from '../shared/relatedTags';

export interface CardField {
  name: string;
  field: FieldDescription;
  /** The arch's `widget`; `badge` shows the value as a badge. */
  widget: string | null;
  /** The arch's `invisible`: the field is read (for the buttons' modifiers) but not shown. */
  invisible?: string | undefined;
  /** `many2many_tags` with `options="{'color_field': 'color'}"`: the related field holding each tag's color. */
  colorField?: string | null;
  /** How its value reads: the widget, `digits` and an amount's currency field. */
  presentation: FieldPresentation;
  /** The arch's `<field>`, whose `decoration-*` tint a badge. */
  node: ArchElement;
}

/**
 * Kanban card as Odoo 20's contacts: the arch's image filling the card's 95 px left side (none without one), the
 * title in bold, contact lines with their icons in the accent color and badges, and the buttons of the arch's `<footer>` (Odoo's card buttons, such as the Apps' Activate), run
 * on the card's record by `ArchButtonRunner`, as a form's: the action they answer is followed, a window action opening
 * above the screen. `many2many_tags` show their tags in
 * their colors; other lines of related records (one2many and many2many counts) are left out.
 */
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
  readonly fields = input.required<CardField[]>();
  readonly buttons = input<ArchElement[]>([]);
  /** A card of a form's one2many: a 44 pixel portrait and a tighter frame. */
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
  /** Whether clicking the card opens its record (Odoo's `can_open`); `<a type="open">` always does. */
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
  /** The card's title: the first field of the arch that is not an image (nor a file type icon). */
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
  /** The first image field of the arch: the card's portrait. */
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
  /** The portrait's 128 px copy, cached by checksum; without an image the card shows the title's initials. */
  protected readonly imageUrl = computed(() =>
    this.contentUrls.recordImage(this.model(), this.record(), this.imageField()),
  );
  /** Odoo's `image_mimetype`: the field holding the MIME type shows as the icon of the file's type. */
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
  /** `many2many_tags` fields: their tags under the lines. */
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

  /** `widget="priority"` fields: their stars beside the badges. */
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

  /** The URL of a link to a field of the card (Odoo's `t-att-href="record.website.raw_value"`), null otherwise. */
  protected linkOf(button: ArchElement): string | null {
    const fieldName = KanbanCard.hrefField.exec(button.attrs['t-att-href'] ?? '')?.[1];
    const url = fieldName ? this.record()[fieldName] : null;
    return button.tag === 'a' && typeof url === 'string' && url !== '' ? url : null;
  }

  /** Runs a button of the card's `<footer>` on its record; window actions it answers open above the screen. */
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
