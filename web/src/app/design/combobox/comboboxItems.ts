/** A choice of a combobox: its key (a selection value, a record id) and the text shown. */
export interface ComboboxOption {
  key: string;
  label: string;
}

/** A row after the choices that does something with the typed text («Search More…», «Create "…"»). */
export interface ComboboxCommand {
  key: string;
  label: string;
}

/** A command chosen, with the text typed when it was. */
export interface ComboboxCommandChoice {
  key: string;
  text: string;
}
