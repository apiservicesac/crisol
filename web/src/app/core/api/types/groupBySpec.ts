export interface GroupBySpec {
  /** Field name, with an optional date granularity: `create_date:month`. */
  groupBy: string;
  label: string;
  /** The `name` of the arch's filter, for `search_default_<name>`; absent for custom groupings. */
  name?: string;
}
