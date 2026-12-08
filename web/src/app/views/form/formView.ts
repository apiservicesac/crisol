import { ChangeDetectionStrategy, Component, computed, effect, inject, input, untracked } from '@angular/core';
import { Router, RouterLink } from '@angular/router';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { injectQuery } from '@tanstack/angular-query';
import { ApiError } from '../../core/api/apiError';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import { ModelApi } from '../../core/api/modelApi';
import { RecordApi } from '../../core/api/recordApi';
import { Viewport } from '../../core/layout/viewport';
import { Button } from '../../design/button/button';
import { Confirmation } from '../../design/confirmDialog/confirmation';
import { EmptyState } from '../../design/emptyState/emptyState';
import { Icon } from '../../design/icon/icon';
import { IconButton } from '../../design/iconButton/iconButton';
import { ToastStore } from '../../core/feedback/toastStore';
import { ActionResolver } from '../../core/router/actionResolver';
import { ActionStack } from '../../core/router/actionStack';
import { CrisolUrl } from '../../core/router/crisolUrl';
import type { RecordReference } from '../../core/router/actionStackEntry';
import type { ResolvedStackEntry } from '../../core/router/resolvedStackEntry';
import { ChatterPanel } from '../chatter/chatterPanel';
import { Breadcrumbs } from '../controlPanel/breadcrumbs';
import { ActionService } from '../../core/actions/actionService';
import { injectTrailBreadcrumbs } from '../controlPanel/trailBreadcrumbs';
import { CollectionStateStore } from '../search/collectionStateStore';
import { ControlPanel } from '../controlPanel/controlPanel';
import { GearMenu, type GearAction } from '../controlPanel/gearMenu';
import { PrintMenu } from '../controlPanel/printMenu';
import { Pager } from '../controlPanel/pager';
import { StatButtons } from '../controlPanel/statButtons';
import { FormContext } from './host/formContext';
import { ArchCapabilities } from '../../core/arch/archCapabilities';
import { describeFormLayout, formFieldNames } from './formLayout';
import { FormSkeleton } from './formSkeleton';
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
    ChatterPanel,
    ControlPanel,
    EmptyState,
    FormNode,
    FormSkeleton,
    GearMenu,
    Icon,
    PrintMenu,
    IconButton,
    Pager,
    RouterLink,
    StatButtons,
    Statusbar,
    TranslocoPipe,
  ],
  providers: [FormContext, RecordEditor],
  templateUrl: './formView.html',
  host: {
    class: 'flex min-h-0 flex-1 flex-col',
    '(document:keydown)': 'saveOnShortcut($event)',
    '(window:beforeunload)': 'warnBeforeUnload($event)',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class FormView implements LeaveConfirmation {
  /** Gear entries of the actions bound to the model: `action:<id>`. */
  private static readonly boundActionPrefix = 'action:';
  /** A field every model that inherits `mail.thread` has: only those show the chatter. */
  private static readonly threadField = 'message_is_follower';

  protected readonly form = inject(FormContext);
  private readonly editor = inject(RecordEditor);
  protected readonly viewport = inject(Viewport);
  private readonly stateStore = inject(CollectionStateStore);
  private readonly crisolUrl = inject(CrisolUrl);
  private readonly actionStack = inject(ActionStack);
  private readonly modelApi = inject(ModelApi);
  private readonly recordApi = inject(RecordApi);
  private readonly router = inject(Router);
  private readonly transloco = inject(TranslocoService);
  private readonly toastStore = inject(ToastStore);
  private readonly confirmation = inject(Confirmation);
  private readonly errorReporter = inject(ErrorReporter);
  private readonly actionService = inject(ActionService);
  private readonly actionResolver = inject(ActionResolver);

  /** The resolved breadcrumb stack; its last entry is the record shown (`resId` an id or `new`). */
  readonly trail = input.required<ResolvedStackEntry[]>();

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

  private readonly fieldsQuery = injectQuery(() => ({
    ...this.modelApi.fieldsQuery(this.model()),
    meta: { errorDisplay: 'inline' },
    enabled: this.model() !== '',
  }));
  private readonly viewQuery = injectQuery(() => ({
    ...this.modelApi.viewQuery(this.model(), 'form'),
    meta: { errorDisplay: 'inline' },
    enabled: this.model() !== '',
  }));
  private readonly arch = computed(() => this.viewQuery.data()?.arch ?? null);
  private readonly fields = computed(() => this.fieldsQuery.data() ?? {});

  private readonly fieldNames = computed(() => formFieldNames(this.arch(), this.fields()));

  private readonly recordQuery = injectQuery(() => ({
    ...this.recordApi.readQuery(this.model(), [this.recordId() ?? 0], this.fieldNames()),
    meta: { errorDisplay: 'inline' },
    enabled: this.recordId() !== null && this.fieldNames().length > 0,
  }));

  protected readonly layout = computed(() => describeFormLayout(this.arch()));
  /** Odoo's `<chatter/>`: shown on records of `mail.thread` models, nothing on the others. */
  protected readonly showsChatter = computed(() => this.layout().chatter && FormView.threadField in this.fields());
  /** Odoo's `create`, `edit` and `delete` of the form arch: New, editing, archiving and deleting. */
  private readonly capabilities = computed(() => ArchCapabilities.of(this.arch()));
  protected readonly canCreate = computed(() => this.capabilities().create);

  protected readonly busy = computed(() => this.form.busy());
  protected readonly setupError = computed(() => {
    const recordError = this.recordQuery.error();
    const missingRecord = recordError instanceof ApiError && recordError.isNotFound;
    return this.fieldsQuery.error() ?? this.viewQuery.error() ?? (missingRecord ? null : recordError);
  });
  protected readonly notFound = computed(
    () => !this.isNew() && this.recordQuery.isSuccess() && this.recordQuery.data().length === 0,
  );
  protected readonly loading = computed(
    () => this.fieldsQuery.isPending() || this.viewQuery.isPending() || (!this.isNew() && this.recordQuery.isPending()),
  );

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
    effect(() => {
      this.form.model.set(this.model());
      this.form.fields.set(this.fields());
      this.form.arch.set(this.arch());
      this.form.recordId.set(this.recordId());
      this.form.editable.set(this.capabilities().edit || this.isNew());
    });
    effect(() => {
      const record = this.recordQuery.data()?.[0] ?? null;
      untracked(() => {
        this.form.state.record.set(record);
      });
    });
    effect(() => {
      this.recordId();
      untracked(() => {
        this.form.state.discard();
        this.form.state.defaults.set({});
        this.form.state.given.set({});
        this.form.invalidFieldNames.set(new Set());
      });
    });
    effect(() => {
      const ready = this.fieldsQuery.isSuccess() && this.viewQuery.isSuccess();
      if (ready && this.isNew()) {
        const context = this.action().context;
        untracked(() => void this.form.startNewRecord(context));
      }
    });
    effect(() => {
      const arch = this.arch();
      if (arch && this.form.state.validationRequested()) {
        const missing = this.form.state.missingRequiredFields(arch, this.fields());
        untracked(() => {
          this.form.invalidFieldNames.set(new Set(missing));
        });
      }
    });
    this.form.runObjectButton = (methodName, methodArguments) => this.runObjectButton(methodName, methodArguments);
  }

  async canLeave(): Promise<boolean> {
    if (!this.form.state.dirty()) {
      return true;
    }
    const leave = await this.confirmation.ask({
      title: this.transloco.translate('form.unsavedTitle'),
      message: this.transloco.translate('form.unsavedMessage'),
      confirmLabel: this.transloco.translate('form.leaveWithoutSaving'),
      cancelLabel: this.transloco.translate('form.stay'),
      danger: true,
    });
    if (leave) {
      this.form.state.discard();
    }
    return leave;
  }

  protected describe(error: unknown): string {
    return this.errorReporter.describe(error);
  }

  protected retry(): void {
    void this.fieldsQuery.refetch();
    void this.viewQuery.refetch();
    void this.recordQuery.refetch();
  }

  protected async save(): Promise<void> {
    if (this.busy() || (!this.isNew() && !this.form.state.dirty())) {
      return;
    }
    const savedId = await this.editor.persist();
    if (savedId !== null) {
      this.toastStore.show('success', this.transloco.translate('form.saved'));
      await this.openSaved(savedId);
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

  protected saveOnShortcut(event: KeyboardEvent): void {
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 's') {
      event.preventDefault();
      void this.save();
    }
  }

  protected warnBeforeUnload(event: BeforeUnloadEvent): void {
    if (this.form.state.dirty()) {
      event.preventDefault();
    }
  }

  private async runObjectButton(methodName: string, methodArguments: object = {}): Promise<void> {
    const outcome = await this.editor.callMethod(methodName, methodArguments);
    if (outcome !== null) {
      await this.openSaved(outcome.recordId);
      await this.actionService.run(outcome.result, (model, resId) => this.openCurrent(model, resId));
    }
  }

  /** A window action a method answered, opened above this record in the breadcrumbs. */
  private async openCurrent(model: string, resId: number | null): Promise<void> {
    const action = this.actionResolver.byModel(model);
    if (action) {
      await this.router.navigateByUrl(
        this.crisolUrl.serialize(this.actionStack.withOpenedAction(this.trail(), action.path, resId)),
      );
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
