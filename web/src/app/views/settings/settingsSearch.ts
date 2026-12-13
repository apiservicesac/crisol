import type { FieldDescriptions } from '../../core/api/types/fieldDescription';
import { SearchText } from '../../core/format/searchText';
import type { SettingsApp } from './settingsArch';
import { SettingsArchReader } from './settingsArchReader';

export class SettingsSearch {
  constructor(
    private readonly fields: FieldDescriptions,
    private readonly query: string,
    private readonly developerTools: string,
  ) {}

  appMatches(app: SettingsApp): boolean {
    return (
      this.blocksMatch(app) ||
      (SettingsArchReader.hasDeveloperTools(app.element) && SearchText.matchesSearch(this.developerTools, this.query))
    );
  }

  noMatches(apps: readonly SettingsApp[]): boolean {
    return (
      this.query.trim() !== '' &&
      !SearchText.matchesSearch(this.developerTools, this.query) &&
      !apps.some((app) => this.blocksMatch(app))
    );
  }

  private blocksMatch(app: SettingsApp): boolean {
    return SettingsArchReader.blocks(app.element).some((block) =>
      SettingsArchReader.blockMatches(block, this.fields, this.query),
    );
  }
}
