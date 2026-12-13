import { UrlOpener } from './urlOpener';

describe('UrlOpener', () => {
  it('accepts web links and paths of this server only', () => {
    expect(UrlOpener.safe('https://example.com/a')?.href).toBe('https://example.com/a');
    expect(UrlOpener.safe('/reports/jobs/7/content')?.pathname).toBe('/reports/jobs/7/content');
    expect(UrlOpener.safe('javascript:alert(1)')).toBeNull();
    expect(UrlOpener.safe('data:text/html,hi')).toBeNull();
  });
});
