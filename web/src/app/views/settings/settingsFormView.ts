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
import type { RecordValues } from '../../core/api/types/recordValues';
import type { ServerRecord } from '../../core/api/types/serverRecord';
import { Viewport } from '../../core/layout/viewport';
import { AppTile } from '../../design/appTile/appTile';
import { Button } from '../../design/button/button';
import { EmptyState } from '../../design/emptyState/emptyState';
import { ToastStore } from '../../core/feedback/toastStore';
import { MenuStore } from '../../core/menus/menuStore';
import type { ResolvedStackEntry } from '../../core/router/resolvedStackEntry';
import { Breadcrumbs } from '../controlPanel/breadcrumbs';
import { injectTrailBreadcrumbs } from '../controlPanel/trailBreadcrumbs';
import { ControlPanel } from '../controlPanel/controlPanel';
import { FormContext } from '../form/host/formContext';
import type { LeaveConfirmation } from '../form/host/unsavedChangesGuard';
import { SettingsArchReader } from './settingsArchReader';
import { SettingsContext } from './settingsContext';
import { FormSkeleton } from '../form/formSkeleton';
import { SettingsNode } from './settingsNode';
import { SettingsModuleChanges } from './settingsModuleChanges';
import { SettingsSearch } from './settingsSearch';
import { ScreenReadiness } from '../shared/screenReadiness';
import { ScreenLoads } from '../shared/screenLoads';
import { ActionService } from '../../core/actions/actionService';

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
  providers: [
    FormContext,
    FormSync,
    SettingsContext,
    SettingsModuleChanges,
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
  private readonly moduleChanges = inject(SettingsModuleChanges);
  private readonly toastStore = inject(ToastStore);
  private readonly transloco = inject(TranslocoService);
  private readonly errorReporter = inject(ErrorReporter);

  readonly trail = input.required<ResolvedStackEntry[]>();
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
  private readonly settingsRecordId = signal<number | null>(null);
  private readonly settingsRecord = signal<ServerRecord | null>(null);

  protected readonly apps = computed(() => {
    const arch = this.viewQuery.data()?.arch;
    return arch ? SettingsArchReader.settingsApps(arch) : [];
  });
  private readonly fragment = signal(this.currentFragment());
  protected readonly selectedApp = computed(() => {
    const apps = this.apps();
    const wanted = this.fragment() ?? this.action().context['module'];
    return apps.find((app) => app.name === wanted) ?? apps[0] ?? null;
  });
  protected readonly shownApps = computed(() => {
    const selected = this.selectedApp();
    const query = this.context.query();
    if (query.trim() !== '') {
      return this.apps().filter((app) => this.search().appMatches(app));
    }
    return selected ? [selected] : [];
  });
  private readonly search = computed(
    () =>
      new SettingsSearch(this.form.fields(), this.context.query(), this.transloco.translate('settings.developerTools')),
  );
  protected readonly noMatches = computed(() => this.search().noMatches(this.apps()));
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

  protected async save(): Promise<void> {
    const recordId = this.form.recordId();
    if (recordId === null || this.form.busy() || !this.form.state.dirty()) {
      return;
    }
    const changes = await this.moduleChanges.confirm(this.model(), this.form.state.changes());
    if (changes === null) {
      return;
    }
    const changesModules = changes.install.length > 0 || changes.uninstall.length > 0;
    this.form.busy.set(true);
    try {
      await this.recordApi.write(this.model(), [recordId], this.form.state.serializedChanges(this.form.fields()));
      const result = await this.recordApi.call(this.model(), 'execute', [recordId]);
      if (changesModules && ServerJson.isRecordObject(result) && result['tag'] === ActionService.reloadTag) {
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

  private currentFragment(): string | null {
    const [, fragment] = this.router.url.split('#');
    return fragment ? decodeURIComponent(fragment) : null;
  }
}
