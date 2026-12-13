import { TestBed } from '@angular/core/testing';
import type { ArchElement } from '../../../../core/api/types/archElement';
import { FormContext } from '../../host/formContext';
import { ImageUrlWidget } from './imageUrlWidget';

describe('ImageUrlWidget', () => {
  async function render(value: string): Promise<HTMLImageElement | null> {
    TestBed.configureTestingModule({ providers: [FormContext] });
    const form = TestBed.inject(FormContext);
    form.state.record.set({ id: 3, qrcode: value });
    const fixture = TestBed.createComponent(ImageUrlWidget);
    const node: ArchElement = { tag: 'field', attrs: { name: 'qrcode', widget: 'image_url' }, children: [] };
    fixture.componentRef.setInput('fieldName', 'qrcode');
    fixture.componentRef.setInput('field', { type: 'char', string: 'QR Code' });
    fixture.componentRef.setInput('node', node);
    fixture.componentRef.setInput('readonly', true);
    fixture.componentRef.setInput('invalid', false);
    fixture.componentRef.setInput('inputId', 'field-qrcode');
    fixture.componentRef.setInput('display', 'block');
    await fixture.whenStable();
    const element: unknown = fixture.nativeElement;
    return element instanceof HTMLElement ? element.querySelector('img') : null;
  }

  it('shows an image address as the image', async () => {
    const image = await render('data:image/svg+xml;base64,PHN2Zy8+');
    expect(image?.getAttribute('src')).toBe('data:image/svg+xml;base64,PHN2Zy8+');
  });

  it('shows nothing for other addresses', async () => {
    expect(await render('javascript:alert(1)')).toBeNull();
  });
});
