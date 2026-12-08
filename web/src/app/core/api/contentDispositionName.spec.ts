import { ContentDisposition } from './contentDisposition';

describe('contentDispositionName', () => {
  it('prefers the UTF-8 name and falls back to the ASCII one', () => {
    expect(
      ContentDisposition.contentDispositionName(
        `inline; filename="Factura_1.pdf"; filename*=UTF-8''Factura%20%C3%B1%201.pdf`,
        'report',
      ),
    ).toBe('Factura ñ 1.pdf');
    expect(ContentDisposition.contentDispositionName('attachment; filename="Card.html"', 'report')).toBe('Card.html');
    expect(ContentDisposition.contentDispositionName(null, 'report')).toBe('report');
  });
});
