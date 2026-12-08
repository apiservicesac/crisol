import { ContentUrls } from './contentUrls';

describe('ContentUrls', () => {
  const urls = new ContentUrls();

  it('builds image URLs with an optional size and cache key', () => {
    expect(urls.image('res.partner', 5, 'image_1920')).toBe('/api/v1/image/res.partner/5/image_1920');
    expect(urls.image('res.partner', 5, 'image_1920', 128, 'abc')).toBe(
      '/api/v1/image/res.partner/5/image_1920/128?unique=abc',
    );
  });

  it('serves the 128 px image of a listed record cached by its checksum', () => {
    expect(urls.recordImage('res.partner', { id: 7, image_128: 'f00d' }, 'image_128')).toBe(
      '/api/v1/image/res.partner/7/image_128/128?unique=f00d',
    );
    expect(urls.recordImage('res.partner', { id: 7, image_128: false }, 'image_128')).toBeNull();
    expect(urls.recordImage('res.partner', { id: 7 }, null)).toBeNull();
  });

  it('builds download URLs of fields and attachments', () => {
    expect(urls.fieldContent('ir.demo', 3, 'file', { download: true, filenameField: 'file_name' })).toBe(
      '/api/v1/content/ir.demo/3/file?download=true&filename_field=file_name',
    );
    expect(urls.fieldContent('ir.demo', 3, 'file')).toBe('/api/v1/content/ir.demo/3/file');
    expect(urls.attachment(9)).toBe('/api/v1/attachments/9/content');
    expect(urls.attachment(9, true)).toBe('/api/v1/attachments/9/content?download=true');
  });
});
