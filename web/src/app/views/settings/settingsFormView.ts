import { ChangeDetectionStrategy, Component, computed, effect, inject, input, signal, untracked } from '@angular/core';
import { SearchInput } from '../../design/searchBox/searchInput';
import { SearchBox } from '../../design/searchBox/searchBox';
import { Router } from '@angular/router';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { QueryClient, injectQuery } from '@tanstack/angular-query';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import { ModelApi } from '../../core/api/modelApi';
import { isRecordObject, trustServerJson } from '../../core/api/narrow';
import { RecordApi } from '../../core/api/recordApi';
import type { RecordValues } from '../../core/api/types/recordValues';
import { Viewport } from '../../core/layout/viewport';
import { AppTile } from '../../design/appTile/appTile';
import { Button } from '../../design/button/button';
import { Confirmation } from '../../design/confirmDialog/confirmation';
import { DialogService } from '../../design/dialog/dialogService';
import { EmptyState } from '../../design/emptyState/emptyState';
import { ToastStore } from '../../core/feedback/toastStore';
import { MenuStore } from '../../core/menus/menuStore';
import { ActionResolver } from '../../core/router/actionResolver';
import { ActionStack } from '../../core/router/actionStack';
import { CrisolUrl } from '../../core/router/crisolUrl';
import type { ResolvedStackEntry } from '../../core/router/resolvedStackEntry';
import { Breadcrumbs } from '../controlPanel/breadcrumbs';
import { injectTrailBreadcrumbs } from '../controlPanel/trailBreadcrumbs';
import { ControlPanel } from '../controlPanel/controlPanel';
import { FormContext } from '../form/host/formContext';
import { FormSkeleton } from '../form/formSkeleton';
import type { LeaveConfirmation } from '../form/host/unsavedChangesGuard';
import type { ModuleChanges } from './moduleChanges';
import { ModuleChangesDialog } from './moduleChangesDialog';
import { blockMatches, blocks, hasDeveloperTools, settingsApps, type SettingsApp } from './settingsArch';
import { matchesSearch } from '../../core/format/searchText';
import { SettingsContext } from './settingsContext';
import { SettingsNode } from './settingsNode';

/**
 * Odoo's settings form (`js_class="base_settings"`): the `<app>` sections of `res.config.settings` with their
 * logos on the left, a search box that hides what does not match and highlights what does, and Save / Discard.
 * Opening it creates the settings record from `default_get`; Save writes the changes and calls `execute`,
 * after confirming the modules that would be installed or uninstalled.
 */
@Component({
  selector: 'crisol-settings-form-view',
  imports: [
    SearchInput,
    SearchBox,
    AppTile,
    Breadcrumbs,
    Button,
    ControlPanel,
    EmptyState,
    FormSkeleton,
    SettingsNode,
    TranslocoPipe,
  ],
  providers: [FormContext, SettingsContext],
  templateUrl: './settingsFormView.html',
  host: {
    class: 'flex min-h-0 flex-1 flex-col',
    '(document:keydown)': 'saveOnShortcut($event)',
    '(window:beforeunload)': 'warnBeforeUnload($event)',
  },
  changeDetection: ChangeDetectionStrategy.OnPush,
})
export class SettingsFormView implements LeaveConfirmation {
  static readonly modulePrefix = 'module_';
  static readonly reloadTag = 'reload';

  protected readonly form = inject(FormContext);
  protected readonly context = inject(SettingsContext);
  protected readonly viewport = inject(Viewport);
  private readonly modelApi = inject(ModelApi);
  private readonly recordApi = inject(RecordApi);
  private readonly menuStore = inject(MenuStore);
  private readonly resolver = inject(ActionResolver);
  private readonly actionStack = inject(ActionStack);
  private readonly crisolUrl = inject(CrisolUrl);
  private readonly router = inject(Router);
  private readonly queryClient = inject(QueryClient);
  private readonly dialogs = inject(DialogService);
  private readonly confirmation = inject(Confirmation);
  private readonly toastStore = inject(ToastStore);
  private readonly transloco = inject(TranslocoService);
  private readonly errorReporter = inject(ErrorReporter);

  /** The resolved stack; its top entry is the settings action. */
  readonly trail = input.required<ResolvedStackEntry[]>();

  protected readonly action = computed(() => {
    const top = this.trail().at(-1);
    if (!top) {
      throw new Error('A settings view needs a stack');
    }
    return top.action;
  });
  private readonly model = computed(() => this.action().model);
  private readonly fieldsQuery = injectQuery(() => ({
    ...this.modelApi.fieldsQuery(this.model()),
    meta: { errorDisplay: 'inline' },
  }));
  private readonly viewQuery = injectQuery(() => ({
    ...this.modelApi.viewQuery(this.model(), 'form'),
    meta: { errorDisplay: 'inline' },
  }));
  private readonly loadError = signal<string | null>(null);
  private loadStarted = false;

  protected readonly apps = computed(() => {
    const arch = this.viewQuery.data()?.arch;
    return arch ? settingsApps(arch) : [];
  });
  private readonly fragment = signal(this.currentFragment());
  /** The app of the URL anchor (`#general_settings`), else the action's `module` context, else the first one. */
  protected readonly selectedApp = computed(() => {
    const apps = this.apps();
    const wanted = this.fragment() ?? this.action().context['module'];
    return apps.find((app) => app.name === wanted) ?? apps[0] ?? null;
  });
  /** While searching, every app shows its matches; otherwise only the selected one. */
  protected readonly shownApps = computed(() => {
    const selected = this.selectedApp();
    const query = this.context.query();
    if (query.trim() !== '') {
      return this.apps().filter((app) => this.appMatches(app, query));
    }
    return selected ? [selected] : [];
  });
  /** Nothing in any app matches the search box. */
  protected readonly noMatches = computed(() => {
    const query = this.context.query();
    if (query.trim() === '') {
      return false;
    }
    const developerTools = this.transloco.translate('settings.developerTools');
    return (
      !matchesSearch(developerTools, query) &&
      !this.apps().some((app) => blocks(app.element).some((block) => blockMatches(block, this.form.fields(), query)))
    );
  });
  protected readonly loading = computed(
    () => this.fieldsQuery.isPending() || this.viewQuery.isPending() || this.form.recordId() === null,
  );
  protected readonly setupError = computed(() => {
    const error = this.fieldsQuery.error() ?? this.viewQuery.error();
    return error ? this.errorReporter.describe(error) : this.loadError();
  });
  private readonly title = computed(() => this.transloco.translate('settings.title'));
  protected readonly breadcrumbs = injectTrailBreadcrumbs(this.trail, this.title);

  constructor() {
    effect(() => {
      const fields = this.fieldsQuery.data();
      const arch = this.viewQuery.data()?.arch ?? null;
      untracked(() => {
        this.form.model.set(this.model());
        this.form.arch.set(arch);
        if (fields) {
          this.form.fields.set(fields);
          if (!this.loadStarted) {
            this.loadStarted = true;
            void this.load();
          }
        }
      });
    });
    this.context.openAction = (actionId) => this.openAction(actionId);
    this.context.runObject = (methodName) => this.runObject(methodName);
  }

  /** An app shows while searching when one of its blocks, or its Developer Tools, matches. */
  private appMatches(app: SettingsApp, query: string): boolean {
    const developerTools = this.transloco.translate('settings.developerTools');
    return (
      blocks(app.element).some((block) => blockMatches(block, this.form.fields(), query)) ||
      (hasDeveloperTools(app.element) && matchesSearch(developerTools, query))
    );
  }

  /** The color of an app: the one of the root menu with the same icon. */
  protected appColor(logo: string | null): string | null {
    return this.menuStore.apps().find((app) => app.icon === logo)?.color ?? null;
  }

  protected selectApp(name: string): void {
    this.fragment.set(name);
    void this.router.navigateByUrl(`${this.router.url.split('#')[0]}#${name}`, { replaceUrl: true });
  }

  protected updateQuery(event: Event): void {
    if (event.target instanceof HTMLInputElement) {
      this.context.query.set(event.target.value);
    }
  }

  async canLeave(): Promise<boolean> {
    if (!this.form.state.dirty()) {
      return true;
    }
    const leave = await this.confirmation.ask({
      title: this.transloco.translate('form.unsavedTitle'),
      message: this.transloco.translate('settings.unsavedMessage'),
      confirmLabel: this.transloco.translate('form.leaveWithoutSaving'),
      cancelLabel: this.transloco.translate('form.stay'),
      danger: true,
    });
    if (leave) {
      this.form.state.discard();
    }
    return leave;
  }

  protected discard(): void {
    this.form.state.discard();
  }

  /** Saves: confirms module changes, writes the changes, runs `execute` and follows its reload. */
  protected async save(): Promise<void> {
    const recordId = this.form.recordId();
    if (recordId === null || this.form.busy() || !this.form.state.dirty()) {
      return;
    }
    const changes = await this.moduleChanges();
    if (changes === null) {
      return;
    }
    const changesModules = changes.install.length > 0 || changes.uninstall.length > 0;
    this.form.busy.set(true);
    try {
      await this.recordApi.write(this.model(), [recordId], this.form.state.serializedChanges(this.form.fields()));
      const result = await this.recordApi.call(this.model(), 'execute', [recordId]);
      if (changesModules && isRecordObject(result) && result['tag'] === SettingsFormView.reloadTag) {
        window.location.reload();
        return;
      }
      await this.queryClient.invalidateQueries();
      this.form.state.discard();
      await this.load();
      this.toastStore.show('success', this.transloco.translate('form.saved'));
    } catch (error) {
      this.errorReporter.report(error);
    } finally {
      this.form.busy.set(false);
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

  /** Creates the settings record from the current values, then reads it back with every field. */
  private async load(): Promise<void> {
    this.loadError.set(null);
    try {
      const current = await this.recordApi.call(this.model(), 'default_get', []);
      const values = isRecordObject(current) ? trustServerJson<RecordValues>(current) : {};
      const recordId = await this.recordApi.create(this.model(), values);
      const records = await this.queryClient.query(
        this.recordApi.readQuery(this.model(), [recordId], Object.keys(this.form.fields())),
      );
      this.form.state.record.set(records[0] ?? null);
      this.form.recordId.set(recordId);
    } catch (error) {
      this.loadError.set(this.errorReporter.describe(error));
    }
  }

  /** The modules the changed `module_*` fields install and uninstall; null when the user cancels. */
  private async moduleChanges(): Promise<ModuleChanges | null> {
    const install: string[] = [];
    const uninstall: string[] = [];
    for (const [name, value] of Object.entries(this.form.state.changes())) {
      if (name.startsWith(SettingsFormView.modulePrefix)) {
        const module = name.slice(SettingsFormView.modulePrefix.length);
        (value === true || value === '1' ? install : uninstall).push(module);
      }
    }
    if (install.length === 0 && uninstall.length === 0) {
      return { install: [], uninstall: [] };
    }
    const changes = trustServerJson<ModuleChanges>(
      await this.recordApi.call(this.model(), 'module_changes', [], { install, uninstall }),
    );
    if (changes.install.length === 0 && changes.uninstall.length === 0) {
      return changes;
    }
    const confirmed = await this.dialogs.open<boolean, ModuleChanges>(ModuleChangesDialog, {
      label: this.transloco.translate('settings.modulesTitle'),
      data: changes,
    });
    return confirmed === true ? changes : null;
  }

  private async openAction(actionId: number): Promise<void> {
    const action = this.resolver.byId(actionId);
    if (action && (await this.canLeave())) {
      await this.router.navigateByUrl(
        this.crisolUrl.serialize(this.actionStack.withOpenedAction(this.trail(), action.path, null)),
      );
    }
  }

  /** Runs a method of the settings and opens the window action it answers (a model and a record). */
  private async runObject(methodName: string): Promise<void> {
    const recordId = this.form.recordId();
    if (recordId === null || !(await this.canLeave())) {
      return;
    }
    try {
      const result = await this.recordApi.call(this.model(), methodName, [recordId]);
      if (!isRecordObject(result) || typeof result['res_model'] !== 'string') {
        return;
      }
      const action = this.resolver.byModel(result['res_model']);
      const resId = typeof result['res_id'] === 'number' ? result['res_id'] : null;
      if (action) {
        await this.router.navigateByUrl(
          this.crisolUrl.serialize(this.actionStack.withOpenedAction(this.trail(), action.path, resId)),
        );
      }
    } catch (error) {
      this.errorReporter.report(error);
    }
  }

  private currentFragment(): string | null {
    const [, fragment] = this.router.url.split('#');
    return fragment ? decodeURIComponent(fragment) : null;
  }
}
