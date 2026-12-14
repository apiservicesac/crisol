export abstract class ClientActionOpener {
  abstract open(tag: string, params: Record<string, unknown>): Promise<boolean>;
}
