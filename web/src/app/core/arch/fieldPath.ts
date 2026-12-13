export class FieldPath {
  static root(path: string): string {
    return path.split('.')[0] ?? path;
  }
}
