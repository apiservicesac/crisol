import { ImageWidget } from './imageWidget';
import {
  configureFileWidget,
  createFileWidget,
  pickFile,
  queryWidget,
  storedChecksum,
} from '../../../../../testing/fileWidgetTesting';

describe('ImageWidget', () => {
  const stored = 'a'.repeat(64);
  const field = { type: 'image', string: 'Image' } as const;

  beforeEach(() => {
    Object.defineProperty(URL, 'createObjectURL', { configurable: true, value: () => 'blob:picked' });
    Object.defineProperty(URL, 'revokeObjectURL', { configurable: true, value: () => undefined });
  });

  it('shows the 256 px copy of the saved image', async () => {
    configureFileWidget('res.partner', { image_1920: stored });
    const fixture = await createFileWidget(ImageWidget, 'image_1920', field);
    expect(queryWidget(fixture, 'img')?.getAttribute('src')).toBe(
      `/api/v1/image/res.partner/5/image_1920/256?unique=${stored}`,
    );
  });

  it('uploads a picked image, previews it and clears it', async () => {
    const form = configureFileWidget('res.partner', { image_1920: false });
    const fixture = await createFileWidget(ImageWidget, 'image_1920', field);
    expect(queryWidget(fixture, 'img')?.getAttribute('src')).toBe('/api/v1/image/res.partner/5/image_1920/256');
    await pickFile(fixture, new File(['png'], 'logo.png', { type: 'image/png' }));
    expect(form.state.values()['image_1920']).toBe(storedChecksum);
    expect(queryWidget(fixture, 'img')?.getAttribute('src')).toBe('blob:picked');
    const clear = queryWidget(fixture, 'button:nth-of-type(2)');
    if (!(clear instanceof HTMLButtonElement)) {
      throw new Error('a clear button');
    }
    clear.click();
    await fixture.whenStable();
    expect(form.state.values()['image_1920']).toBe(false);
    expect(queryWidget(fixture, 'img')).toBeNull();
  });
});
