import { TestBed, type ComponentFixture } from '@angular/core/testing';
import type { Type } from '@angular/core';
import { provideRouter } from '@angular/router';
import { TranslocoTestingModule } from '@jsverse/transloco';
import { ContentApi } from '../app/core/api/contentApi';
import type { FieldDescription } from '../app/core/api/types/fieldDescription';
import type { RecordValues } from '../app/core/api/types/recordValues';
import type { StoredContent } from '../app/core/api/types/storedContent';
import type { ArchElement } from '../app/core/api/types/archElement';
import { FormContext } from '../app/views/form/host/formContext';
import type { FieldWidget } from '../app/views/form/widgets/fieldWidget';

/** The checksum the test content API answers for every stored file. */
export const storedChecksum = 'c'.repeat(64);

/** Test bed of the file widgets: a form on record 5 of `model` and a content API that stores every file. */
export function configureFileWidget(model: string, record: RecordValues): FormContext {
  const contentApi: Pick<ContentApi, 'storeContent'> = {
    storeContent: (file: File): Promise<StoredContent> =>
      Promise.resolve({
        checksum: storedChecksum,
        name: file.name,
        mimetype: 'image/png',
        file_size: file.size,
      }),
  };
  TestBed.configureTestingModule({
    imports: [TranslocoTestingModule.forRoot({ langs: { es: {} }, translocoConfig: { defaultLang: 'es' } })],
    providers: [provideRouter([]), FormContext, { provide: ContentApi, useValue: contentApi }],
  });
  const form = TestBed.inject(FormContext);
  form.model.set(model);
  form.recordId.set(5);
  form.state.record.set({ id: 5, ...record });
  return form;
}

export async function createFileWidget<Widget extends FieldWidget>(
  widget: Type<Widget>,
  fieldName: string,
  field: FieldDescription,
  attrs: Record<string, string> = {},
): Promise<ComponentFixture<Widget>> {
  const fixture = TestBed.createComponent(widget);
  const node: ArchElement = { tag: 'field', attrs: { name: fieldName, ...attrs }, children: [] };
  fixture.componentRef.setInput('fieldName', fieldName);
  fixture.componentRef.setInput('field', field);
  fixture.componentRef.setInput('node', node);
  fixture.componentRef.setInput('readonly', false);
  fixture.componentRef.setInput('invalid', false);
  fixture.componentRef.setInput('inputId', `field-${fieldName}`);
  fixture.componentRef.setInput('display', 'block');
  await fixture.whenStable();
  return fixture;
}

/** Picks `file` in the widget's file input. */
export async function pickFile(fixture: ComponentFixture<unknown>, file: File): Promise<void> {
  const element: unknown = fixture.nativeElement;
  const picker = element instanceof HTMLElement ? element.querySelector('input[type=file]') : null;
  if (!(picker instanceof HTMLInputElement)) {
    throw new Error('the widget has no file input');
  }
  Object.defineProperty(picker, 'files', { configurable: true, value: { length: 1, item: () => file } });
  picker.dispatchEvent(new Event('change'));
  await fixture.whenStable();
  await new Promise((resolve) => setTimeout(resolve));
  await fixture.whenStable();
}

export function queryWidget(fixture: ComponentFixture<unknown>, selector: string): Element | null {
  const element: unknown = fixture.nativeElement;
  return element instanceof HTMLElement ? element.querySelector(selector) : null;
}
