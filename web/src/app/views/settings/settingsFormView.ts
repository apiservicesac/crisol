import {
  ChangeDetectionStrategy,
  Component,
  computed,
  effect,
  inject,
  input,
  output,
  signal,
  untracked,
} from '@angular/core';
import { PageTitle } from '../../core/router/pageTitle';
import { HotkeyRegistry } from '../../core/hotkeys/hotkeyRegistry';
import { FormSync } from '../form/host/formSync';
import { ArchButtonHost } from '../../core/actions/archButtonHost';
import { ScreenTrail } from '../../core/router/screenTrail';
import { UnsavedChanges } from '../form/host/unsavedChanges';
import { SettingsButtonHost } from './settingsButtonHost';
import { SearchInput } from '../../design/searchBox/searchInput';
import { SearchBox } from '../../design/searchBox/searchBox';
import { Router } from '@angular/router';
import { TranslocoPipe, TranslocoService } from '@jsverse/transloco';
import { QueryClient, injectQuery } from '@tanstack/angular-query';
import { ErrorReporter } from '../../core/feedback/errorReporter';
import { ModelApi } from '../../core/api/modelApi';
import { ServerJson } from '../../core/api/serverJson';
import { RecordApi } from '../../core/api/recordApi';
import type { RecordValues, ServerRecord } from '../../core/api/types/recordValues';
import { Viewport } from '../../core/layout/viewport';
import { AppTile } from '../../design/appTile/appTile';
import { Button } from '../../design/button/button';
import { DialogService } from '../../design/dialog/dialogService';
import { EmptyState } from '../../design/emptyState/emptyState';
import { ToastStore } from '../../core/feedback/toastStore';
import { MenuStore } from '../../core/menus/menuStore';
import type { ResolvedStackEntry } from '../../core/router/resolvedStackEntry';
import { Breadcrumbs } from '../controlPanel/breadcrumbs';
import { injectTrailBreadcrumbs } from '../controlPanel/trailBreadcrumbs';
import { ControlPanel } from '../controlPanel/controlPanel';
import { FormContext } from '../form/host/formContext';
import type { LeaveConfirmation } from '../form/host/unsavedChangesGuard';
import type { ModuleChanges } from './moduleChanges';
import { ModuleChangesDialog } from './moduleChangesDialog';
import { type SettingsApp } from './settingsArch';
import { SettingsArchReader } from './settingsArchReader';
import { SearchText } from '../../core/format/searchText';
import { SettingsContext } from './settingsContext';
import { SettingsNode } from './settingsNode';
import { ScreenReadiness } from '../shared/screenReadiness';
import { ScreenLoads } from '../shared/screenLoads';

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
    SettingsNode,
    TranslocoPipe,
  ],
  providers: [
    FormContext,
    FormSync,
    SettingsContext,
    UnsavedChanges,
    { provide: UnsavedChanges.messageKey, useValue: 'settings.unsavedMessage' },
    ScreenLoads,
    ScreenTrail,
    { provide: ArchButtonHost, useClass: SettingsButtonHost },
  ],
  templateUrl: './settingsFormView.html',
  host: {
    class: 'flex min-h-0 flex-1 flex-col',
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
  private readonly router = inject(Router);
  private readonly unsavedChanges = inject(UnsavedChanges);
  private readonly screenTrail = inject(ScreenTrail);
  private readonly queryClient = inject(QueryClient);
  private readonly dialogs = inject(DialogService);
  private readonly toastStore = inject(ToastStore);
  private readonly transloco = inject(TranslocoService);
  private readonly errorReporter = inject(ErrorReporter);

  /** The resolved stack; its top entry is the settings action. */
  readonly trail = input.required<ResolvedStackEntry[]>();
  /** The settings record, its form and the breadcrumbs have loaded: the screen can show complete. */
  readonly screenReady = output();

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
  /** The settings record of this visit, created from `default_get`. */
  private readonly settingsRecordId = signal<number | null>(null);
  private readonly settingsRecord = signal<ServerRecord | null>(null);

  protected readonly apps = computed(() => {
    const arch = this.viewQuery.data()?.arch;
    return arch ? SettingsArchReader.settingsApps(arch) : [];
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
      !SearchText.matchesSearch(developerTools, query) &&
      !this.apps().some((app) =>
        SettingsArchReader.blocks(app.element).some((block) =>
          SettingsArchReader.blockMatches(block, this.form.fields(), query),
        ),
      )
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
    inject(FormSync).follow({
      model: this.model,
      fields: computed(() => this.fieldsQuery.data() ?? {}),
      arch: computed(() => this.viewQuery.data()?.arch ?? null),
      recordId: this.settingsRecordId,
      record: this.settingsRecord,
      newRecordContext: signal(null),
    });
    effect(() => {
      if (this.fieldsQuery.isSuccess() && !this.loadStarted) {
        this.loadStarted = true;
        untracked(() => void this.load());
      }
    });
    ScreenReadiness.announce(
      computed(() => this.setupError() !== null || (!this.loading() && this.breadcrumbs.loaded())),
      this.screenReady,
    );
    inject(HotkeyRegistry).register('s', () => void this.save());
    const pageTitle = inject(PageTitle);
    effect(() => {
      pageTitle.show(this.title());
    });
    effect(() => {
      this.screenTrail.entries.set(this.trail());
    });
  }

  /** An app shows while searching when one of its SettingsArchReader.blocks, or its Developer Tools, matches. */
  private appMatches(app: SettingsApp, query: string): boolean {
    const developerTools = this.transloco.translate('settings.developerTools');
    return (
      SettingsArchReader.blocks(app.element).some((block) =>
        SettingsArchReader.blockMatches(block, this.form.fields(), query),
      ) ||
      (SettingsArchReader.hasDeveloperTools(app.element) && SearchText.matchesSearch(developerTools, query))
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

  canLeave(): Promise<boolean> {
    return this.unsavedChanges.canLeave();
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
      if (changesModules && ServerJson.isRecordObject(result) && result['tag'] === SettingsFormView.reloadTag) {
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

  /** Creates the settings record from the current values, then reads it back with every field. */
  private async load(): Promise<void> {
    this.loadError.set(null);
    try {
      const current = await this.recordApi.call(this.model(), 'default_get', []);
      const values = ServerJson.isRecordObject(current) ? ServerJson.trustServerJson<RecordValues>(current) : {};
      const recordId = await this.recordApi.create(this.model(), values);
      const records = await this.queryClient.query(
        this.recordApi.readQuery(this.model(), [recordId], Object.keys(this.form.fields())),
      );
      this.settingsRecord.set(records[0] ?? null);
      this.settingsRecordId.set(recordId);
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
    const changes = ServerJson.trustServerJson<ModuleChanges>(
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

  private currentFragment(): string | null {
    const [, fragment] = this.router.url.split('#');
    return fragment ? decodeURIComponent(fragment) : null;
  }
}
