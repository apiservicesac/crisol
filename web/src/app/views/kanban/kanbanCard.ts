import { ChangeDetectionStrategy, Component, computed, inject, input, output, signal } from '@angular/core';
import { QueryClient } from '@tanstack/angular-query';
import { ErrorDescriber } from '../../core/api/errorDescriber';
import { RecordApi } from '../../core/api/recordApi';
import type { ArchElement } from '../../core/api/types/viewArch';
import { evaluateModifier } from '../../core/arch/expressions/expressionEvaluator';
import { Button } from '../../design/button/button';
import { ToastStore } from '../../core/feedback/toastStore';
import { ActionRunner } from '../../core/actions/actionRunner';
import { ContentUrls } from '../../core/api/contentUrls';
import { relationIds } from '../../core/api/narrow';
import type { FieldDescription } from '../../core/api/types/fieldDescription';
import type { ServerRecord } from '../../core/api/types/recordValues';
import { FieldFormatter } from '../../core/format/fieldFormatter';
import { Badge } from '../../design/badge/badge';
import { Icon } from '../../design/icon/icon';
import type { IconName } from '../../design/icon/iconSet';
import { mimetypeIcon } from '../../design/icon/mimetypeIcon';
import { textContent } from '../../core/arch/archQueries';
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
}

/**
 * Kanban card as in the mockups: the arch's image as portrait (none without one), the title, contact lines with
 * icons and badges, and the object buttons of the arch's `<footer>` (Odoo's card buttons, such as the Apps'
 * Activate), which run on the card's record and follow the action they answer. `many2many_tags` show their tags in
 * their colors; other lines of related records (one2many and many2many counts) are left out.
 */
@Component({
  selector: 'crisol-kanban-card',
  imports: [Badge, Button, Icon, RelatedTags],
  template: `
    <button
      type="button"
      class="flex min-h-28 w-full flex-1 items-stretch text-left"
      [class.cursor-default]="!openable()"
      (click)="openable() && opened.emit()"
    >
      @if (imageUrl(); as url) {
        <span class="w-19 shrink-0 bg-sunken" aria-hidden="true">
          <img class="size-full object-cover" alt="" loading="lazy" [src]="url" />
        </span>
      } @else if (typeIcon(); as icon) {
        <span class="grid w-19 shrink-0 place-items-center bg-sunken text-muted" aria-hidden="true">
          <crisol-icon [name]="icon" [size]="32" />
        </span>
      }
      <span class="flex min-w-0 flex-1 flex-col gap-0.75 px-3 py-2.5">
        <b class="truncate font-semibold">{{ title() }}</b>
        @for (line of lines(); track line.name) {
          <span class="flex min-w-0 items-center gap-1.5 text-sm text-muted">
            @if (line.icon; as icon) {
              <crisol-icon [name]="icon" [size]="14" />
            }
            <span class="truncate">{{ line.text }}</span>
          </span>
        }
        @for (tags of tagFields(); track tags.name) {
          <crisol-related-tags
            class="pt-1"
            [relation]="tags.field.relation ?? ''"
            [ids]="tags.ids"
            [colorField]="tags.colorField ?? null"
          />
        }
        @if (badges().length > 0) {
          <span class="mt-auto flex flex-wrap items-center gap-1.5 pt-1">
            @for (badge of badges(); track $index) {
              <crisol-badge>{{ badge }}</crisol-badge>
            }
          </span>
        }
      </span>
    </button>
    @if (visibleButtons().length > 0) {
      <div class="flex flex-wrap gap-1.5 border-t border-line px-3 py-2">
        @for (button of visibleButtons(); track $index) {
          @if (linkOf(button); as url) {
            <a crisol-button variant="secondary" target="_blank" rel="noopener noreferrer" [href]="url">
              {{ labelOf(button) }}
            </a>
          } @else {
            <button
              crisol-button
              type="button"
              [variant]="highlighted(button) ? 'primary' : 'secondary'"
              [disabled]="busy()"
              (click)="press(button)"
            >
              {{ labelOf(button) }}
            </button>
          }
        }
      </div>
    }
  `,
  host: {
    class:
      'flex h-full flex-col overflow-hidden rounded-xl border border-line bg-surface transition-shadow hover:shadow-float',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class KanbanCard {
  private static readonly badgeWidget = 'badge';
  private static readonly mimetypeWidget = 'image_mimetype';
  private static readonly tagsWidget = 'many2many_tags';
  private static readonly hrefField = /^record\.(\w+)\.raw_value$/;
  private static readonly lineIcons: Record<string, IconName | undefined> = {
    city: 'mapPin',
    email: 'mail',
    phone: 'phone',
    mobile: 'phone',
  };

  private readonly formatter = inject(FieldFormatter);
  private readonly contentUrls = inject(ContentUrls);
  readonly model = input.required<string>();
  readonly record = input.required<ServerRecord>();
  readonly fields = input.required<CardField[]>();
  readonly buttons = input<ArchElement[]>([]);
  readonly opened = output();

  private readonly recordApi = inject(RecordApi);
  private readonly shownFields = computed(() =>
    this.fields().filter((cardField) => !evaluateModifier(cardField.invisible, this.record())),
  );
  private readonly actionRunner = inject(ActionRunner);
  private readonly queryClient = inject(QueryClient);
  private readonly toastStore = inject(ToastStore);
  private readonly errorDescriber = inject(ErrorDescriber);
  protected readonly busy = signal(false);
  /** Whether clicking the card opens its record (Odoo's `can_open`); `<a type="open">` always does. */
  readonly openable = input(true);
  protected readonly visibleButtons = computed(() =>
    this.buttons().filter(
      (button) =>
        !evaluateModifier(button.attrs['invisible'], this.record()) &&
        (button.tag !== 'a' || button.attrs['type'] === 'open' || this.linkOf(button) !== null),
    ),
  );

  private readonly texts = computed(() =>
    this.shownFields().map((cardField) => ({
      ...cardField,
      text: this.formatter.format(this.record()[cardField.name], cardField.field, cardField.widget),
    })),
  );
  /** The card's title: the first field of the arch that is not an image (nor a file type icon). */
  private readonly titleField = computed(
    () =>
      this.texts().find((entry) => entry.field.type !== 'image' && entry.widget !== KanbanCard.mimetypeWidget) ?? null,
  );
  protected readonly title = computed(() => {
    const displayName = this.record()['display_name'];
    return this.titleField()?.text || (typeof displayName === 'string' ? displayName : `#${this.record().id}`);
  });
  /** The card's portrait: the first image field of the arch (its 128 px copy, cached by checksum). */
  protected readonly imageUrl = computed(() =>
    this.contentUrls.recordImage(
      this.model(),
      this.record(),
      this.fields().find((cardField) => cardField.field.type === 'image')?.name ?? null,
    ),
  );
  /** Odoo's `image_mimetype`: the field holding the MIME type shows as the icon of the file's type. */
  protected readonly typeIcon = computed(() => {
    const mimetypeField = this.fields().find((cardField) => cardField.widget === KanbanCard.mimetypeWidget);
    const mimetype = mimetypeField ? this.record()[mimetypeField.name] : null;
    return typeof mimetype === 'string' ? mimetypeIcon(mimetype) : null;
  });
  protected readonly lines = computed(() =>
    this.texts()
      .filter(
        (entry) =>
          entry.name !== this.titleField()?.name &&
          entry.text !== '' &&
          entry.widget !== KanbanCard.badgeWidget &&
          entry.widget !== KanbanCard.mimetypeWidget &&
          !KanbanCard.isRelationList(entry.field),
      )
      .map((entry) => ({ name: entry.name, text: entry.text, icon: KanbanCard.lineIcons[entry.name] ?? null })),
  );
  /** `many2many_tags` fields: their tags under the lines. */
  protected readonly tagFields = computed(() =>
    this.shownFields().flatMap((cardField) => {
      const ids = relationIds(this.record()[cardField.name]);
      return cardField.widget === KanbanCard.tagsWidget && cardField.field.type === 'many2many' && ids.length > 0
        ? [{ ...cardField, ids }]
        : [];
    }),
  );
  protected readonly badges = computed(() =>
    this.texts()
      .filter((entry) => entry.widget === KanbanCard.badgeWidget && entry.text !== '')
      .map((entry) => entry.text),
  );

  protected highlighted(button: ArchElement): boolean {
    const classes = button.attrs['class'] ?? '';
    return classes.includes('btn-primary') || classes.includes('oe_highlight');
  }

  protected labelOf(button: ArchElement): string {
    return button.attrs['string'] ?? (textContent(button) || (button.attrs['name'] ?? ''));
  }

  /** The URL of a link to a field of the card (Odoo's `t-att-href="record.website.raw_value"`), null otherwise. */
  protected linkOf(button: ArchElement): string | null {
    const fieldName = KanbanCard.hrefField.exec(button.attrs['t-att-href'] ?? '')?.[1];
    const url = fieldName ? this.record()[fieldName] : null;
    return button.tag === 'a' && typeof url === 'string' && url !== '' ? url : null;
  }

  protected async press(button: ArchElement): Promise<void> {
    if (button.attrs['type'] === 'open') {
      this.opened.emit();
      return;
    }
    const methodName = button.attrs['name'];
    if (button.attrs['type'] !== 'object' || !methodName) {
      return;
    }
    this.busy.set(true);
    try {
      const result = await this.recordApi.call(this.model(), methodName, [this.record().id]);
      await this.queryClient.invalidateQueries({ queryKey: RecordApi.modelKey(this.model()) });
      await this.actionRunner.run(result);
    } catch (error) {
      this.toastStore.show('danger', this.errorDescriber.describe(error));
    } finally {
      this.busy.set(false);
    }
  }

  private static isRelationList(field: FieldDescription): boolean {
    return field.type === 'one2many' || field.type === 'many2many';
  }
}
