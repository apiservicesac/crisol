import { ChangeDetectionStrategy, Component, computed, effect, inject, input, output, untracked } from '@angular/core';
import { PageTitle } from '../../core/router/pageTitle';
import { InstalledAddons } from '../../core/registry/installedAddons';
import { RegistryTokens } from '../../core/registry/registryTokens';
import { AddonOutlet } from '../shared/addonOutlet';
import { ScreenReadiness } from '../shared/screenReadiness';
import { ScreenLoads } from '../shared/screenLoads';
import { HotkeyRegistry } from '../../core/hotkeys/hotkeyRegistry';
import { FormLoader } from './host/formLoader';
import { FormSync } from './host/formSync';
import { UnsavedChanges } from './host/unsavedChanges';
import { FormButtonHost } from './host/formButtonHost';
import { ScreenTrail } from '../../core/router/screenTrail';
import { ArchButtonHost } from '../../core/actions/archButtonHost';
import { Router, RouterLink } from '@angular/router';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import { Viewport } from '../../core/layout/viewport';
import { Button } from '../../design/button/button';
import { EmptyState } from '../../design/emptyState/emptyState';
import { Icon } from '../../design/icon/icon';
import { IconButton } from '../../design/iconButton/iconButton';
import { ToastStore } from '../../core/feedback/toastStore';
import { ActionResolver } from '../../core/router/actionResolver';
import { ActionStack } from '../../core/router/actionStack';
import { CrisolUrl } from '../../core/router/crisolUrl';
import type { RecordReference } from '../../core/router/actionStackEntry';
import type { ResolvedStackEntry } from '../../core/router/resolvedStackEntry';
import { Breadcrumbs } from '../controlPanel/breadcrumbs';
import { ActionService } from '../../core/actions/actionService';
import { injectTrailBreadcrumbs } from '../controlPanel/trailBreadcrumbs';
import { CollectionStateStore } from '../search/collectionStateStore';
import { ControlPanel } from '../controlPanel/controlPanel';
import { GearMenu, type GearAction } from '../controlPanel/gearMenu';
import { Pager } from '../controlPanel/pager';
import { StatButtons } from '../controlPanel/statButtons';
import { FormContext } from './host/formContext';
import { ArchCapabilities } from '../../core/arch/archCapabilities';
import { FormLayoutReader } from './formLayoutReader';
import { HeaderOverflow } from './headerOverflow';
import { ExpressionEvaluator } from '../../core/arch/expressions/expressionEvaluator';
import { FormNode } from './nodes/formNode';
import { Statusbar } from './statusbar';
import { RecordEditor } from './host/recordEditor';
import type { LeaveConfirmation } from './host/unsavedChangesGuard';

/** The record on top of the stack in its form view, with control panel, header, sheet and history. */
@Component({
  selector: 'crisol-form-view',
  imports: [
    Breadcrumbs,
    Button,
    AddonOutlet,
    ControlPanel,
    EmptyState,
    FormNode,
    HeaderOverflow,
    GearMenu,
    Icon,
    IconButton,
    Pager,
    RouterLink,
    StatButtons,
    Statusbar,
    TranslocoPipe,
  ],
  providers: [
    FormContext,
    FormLoader,
    FormSync,
    RecordEditor,
    UnsavedChanges,
    ScreenLoads,
    ScreenTrail,
    { provide: ArchButtonHost, useClass: FormButtonHost },
  ],
  templateUrl: './formView.html',
  host: { class: 'flex min-h-0 flex-1 flex-col' },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FormView implements LeaveConfirmation {
  /** Gear entries of the actions bound to the model: `action:<id>`. */
  private static readonly boundActionPrefix = 'action:';
  /** A field every model that inherits `mail.thread` has: only those show the chatter. */
  private static readonly threadField = 'message_is_follower';

  protected readonly form = inject(FormContext);
  private readonly loader = inject(FormLoader);
  private readonly editor = inject(RecordEditor);
  protected readonly viewport = inject(Viewport);
  private readonly stateStore = inject(CollectionStateStore);
  private readonly crisolUrl = inject(CrisolUrl);
  private readonly actionStack = inject(ActionStack);
  private readonly router = inject(Router);
  private readonly transloco = inject(TranslocoService);
  private readonly toastStore = inject(ToastStore);
  private readonly unsavedChanges = inject(UnsavedChanges);
  private readonly screenTrail = inject(ScreenTrail);
  private readonly errorReporter = inject(ErrorReporter);
  private readonly actionService = inject(ActionService);
  private readonly actionResolver = inject(ActionResolver);

  /** The resolved breadcrumb stack; its last entry is the record shown (`resId` an id or `new`). */
  readonly trail = input.required<ResolvedStackEntry[]>();
  /** The record (or a new one's defaults), its form and the breadcrumbs have loaded: the screen can show complete. */
  readonly screenReady = output();

  private readonly top = computed(() => {
    const top = this.trail().at(-1);
    if (!top) {
      throw new Error('A form view needs a stack');
    }
    return top;
  });
  protected readonly action = computed(() => this.top().action);
  protected readonly recordId = computed(() => {
    const resId = this.top().resId;
    return typeof resId === 'number' ? resId : null;
  });
  private readonly model = computed(() => this.action().model);
  protected readonly isNew = computed(() => this.recordId() === null);
  /** The record the Print menu prints: the one shown, once saved. */
  protected readonly printedIds = computed(() => {
    const id = this.recordId();
    return id === null ? [] : [id];
  });
  /** The previous breadcrumb: the list or kanban the record was opened from. */
  protected readonly parentUrl = computed(() => this.crisolUrl.serialize(this.actionStack.parent(this.trail())));

  private readonly arch = computed(() => this.loader.arch());
  private readonly fields = computed(() => this.loader.fields());

  protected readonly layout = computed(() => FormLayoutReader.describeFormLayout(this.arch()));
  /** The header's buttons their `invisible` leaves shown: on a phone the first stays and the rest go to a menu. */
  protected readonly visibleHeaderButtons = computed(() =>
    this.layout().headerButtons.filter(
      (element) => !ExpressionEvaluator.evaluateModifier(element.attrs['invisible'], this.form.state.values()),
    ),
  );
  private readonly chatters = (inject(RegistryTokens.formChatter, { optional: true }) ?? []).flat();
  private readonly addons = inject(InstalledAddons);
  /**
   * Odoo's `<chatter/>`: shown on records of `mail.thread` models by the module that brings it (`mail`), nothing on
   * the others.
   */
  protected readonly chatter = computed(() =>
    this.layout().chatter && FormView.threadField in this.fields()
      ? (this.addons.filter(this.chatters).at(-1) ?? null)
      : null,
  );
  /** Odoo's `create`, `edit` and `delete` of the form arch: New, editing, archiving and deleting. */
  private readonly capabilities = computed(() => ArchCapabilities.of(this.arch()));
  protected readonly canCreate = computed(() => this.capabilities().create);

  protected readonly busy = computed(() => this.form.busy());
  protected readonly setupError = computed(() => this.loader.setupError());

  protected readonly notFound = computed(() => this.loader.notFound());
  protected readonly loading = computed(() => this.loader.loading());

  protected readonly recordName = computed(() => {
    const name = this.form.state.values()['name'];
    if (this.isNew()) {
      return typeof name === 'string' && name !== '' ? name : this.transloco.translate('form.newRecord');
    }
    return typeof name === 'string' && name !== '' ? name : `#${this.recordId() ?? ''}`;
  });
  protected readonly breadcrumbs = injectTrailBreadcrumbs(this.trail, this.recordName);

  protected readonly recordIds = computed(() => this.stateStore.peek(this.action().id)?.recordIds() ?? []);
  protected readonly position = computed(() => {
    const recordId = this.recordId();
    return recordId === null ? -1 : this.recordIds().indexOf(recordId);
  });

  protected readonly missingLabels = computed(() =>
    this.form.state.validationRequested()
      ? [...this.form.invalidFieldNames()].map((name) => this.fields()[name]?.string ?? name)
      : [],
  );

  protected readonly gearActions = computed<GearAction[]>(() => {
    const actions: GearAction[] = [];
    const active = this.form.state.values()['active'];
    if (this.fields()['active'] && !this.isNew() && this.capabilities().edit) {
      actions.push(
        active === false
          ? {
              value: 'unarchive',
              label: this.transloco.translate('actions.unarchive'),
              icon: 'unarchive',
              disabled: false,
            }
          : { value: 'archive', label: this.transloco.translate('actions.archive'), icon: 'archive', disabled: false },
      );
    }
    for (const bound of this.actionResolver.boundTo(this.model())) {
      actions.push({
        value: `${FormView.boundActionPrefix}${bound.id}`,
        label: bound.name,
        icon: 'arrowRight',
        disabled: this.isNew(),
      });
    }
    if (this.capabilities().delete) {
      actions.push({
        value: 'delete',
        label: this.transloco.translate('actions.delete'),
        icon: 'trash',
        disabled: this.isNew(),
      });
    }
    return actions;
  });

  constructor() {
    this.loader.load({ model: this.model, recordId: this.recordId });
    inject(FormSync).follow({
      model: this.model,
      fields: this.fields,
      arch: this.arch,
      recordId: this.recordId,
      record: this.loader.record,
      newRecordContext: computed(() => (this.loader.ready() && this.isNew() ? this.action().context : null)),
      editable: computed(() => this.capabilities().edit || this.isNew()),
    });
    ScreenReadiness.announce(
      computed(
        () =>
          this.setupError() !== null ||
          this.notFound() ||
          (!this.loading() && this.breadcrumbs.loaded() && (!this.isNew() || this.form.defaultsLoaded())),
      ),
      this.screenReady,
    );
    inject(HotkeyRegistry).register('s', () => void this.save());
    const pageTitle = inject(PageTitle);
    effect(() => {
      pageTitle.show(this.recordName());
    });
    effect(() => {
      this.screenTrail.entries.set(this.trail());
    });
    effect(() => {
      const created = this.editor.created();
      if (created !== null) {
        untracked(() => void this.openSaved(created));
      }
    });
  }

  canLeave(): Promise<boolean> {
    return this.unsavedChanges.canLeave();
  }

  protected describe(error: unknown): string {
    return this.errorReporter.describe(error);
  }

  protected retry(): void {
    this.loader.retry();
  }

  protected async save(): Promise<void> {
    if (this.busy() || (!this.isNew() && !this.form.state.dirty())) {
      return;
    }
    if ((await this.editor.persist()) !== null) {
      this.toastStore.show('success', this.transloco.translate('form.saved'));
    }
  }

  protected discard(): void {
    if (this.isNew()) {
      this.form.state.discard();
      void this.router.navigateByUrl(this.parentUrl());
    } else {
      this.form.state.discard();
      this.form.invalidFieldNames.set(new Set());
    }
  }

  protected createRecord(): void {
    void this.showRecord(CrisolUrl.newRecord);
  }

  protected async moveRecord(step: number): Promise<void> {
    const targetId = this.recordIds()[this.position() + step];
    if (targetId === undefined || (this.form.state.dirty() && (await this.editor.persist()) === null)) {
      return;
    }
    void this.showRecord(targetId);
  }

  protected async runGearAction(value: string): Promise<void> {
    const recordId = this.recordId();
    if (recordId === null) {
      return;
    }
    if (value.startsWith(FormView.boundActionPrefix)) {
      const bound = this.actionResolver.byId(Number(value.slice(FormView.boundActionPrefix.length)));
      if (bound) {
        await this.actionService.openAction(bound, recordId);
      }
      return;
    }
    if (value === 'archive' || value === 'unarchive') {
      await this.editor.setActive(recordId, value === 'unarchive');
    } else if (value === 'delete' && (await this.editor.delete(recordId, this.recordName()))) {
      this.stateStore.peek(this.action().id)?.recordIds.update((ids) => ids.filter((id) => id !== recordId));
      await this.router.navigateByUrl(this.parentUrl(), { replaceUrl: true });
    }
  }

  /** A record created by this form gets its own URL (and a place in the pager). */
  private async openSaved(savedId: number): Promise<void> {
    if (!this.isNew()) {
      return;
    }
    this.stateStore
      .peek(this.action().id)
      ?.recordIds.update((ids) => (ids.includes(savedId) ? ids : [...ids, savedId]));
    await this.showRecord(savedId, true);
  }

  /** Another record of the same action in this form: pager, "New", a record just created. */
  private showRecord(resId: RecordReference, replaceUrl = false): Promise<boolean> {
    return this.router.navigateByUrl(
      this.crisolUrl.serialize(this.actionStack.withRecordReplaced(this.trail(), resId)),
      {
        replaceUrl,
      },
    );
  }
}
