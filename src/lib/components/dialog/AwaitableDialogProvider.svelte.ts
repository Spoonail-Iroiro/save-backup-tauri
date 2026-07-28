import type { Snippet } from 'svelte';

type PromiseHandler<T> = {
  resolve: (value: T | PromiseLike<T>) => void;
  reject: () => void;
};

type DescriptionT<T> = string | Snippet<[T]>;

type DescriptionType = DescriptionT<unknown>;

// T = Button id union, such as 'OK' | 'Cancel'
export class AwaitableDialogProvider<T extends string> {
  public isOpened = $state(false);
  public title: string | null = $state(null);
  public description: DescriptionType | null = $state(null);
  public data: unknown | null = $state(null);
  dialogClosedPromiseHandler: PromiseHandler<T> | null = $state(null);

  public async openDialog<V>(title?: string, description?: DescriptionT<V>, data?: V): Promise<T> {
    const prom: Promise<T> = new Promise((resolve, reject) => {
      this.dialogClosedPromiseHandler?.reject();
      this.dialogClosedPromiseHandler = { resolve, reject };
    });

    this.title = title ?? null;
    this.description = (description as DescriptionType) ?? null;
    this.data = data ?? {};

    this.isOpened = true;

    return await prom;
  }

  public async openDialogWithDesc<V>(description?: DescriptionT<V>, data?: V): Promise<T> {
    return await this.openDialog(undefined, description, data);
  }

  // onAnswer handler
  public onAnswer(button: T) {
    this.dialogClosedPromiseHandler?.resolve(button);
    this.dialogClosedPromiseHandler = null;
  }
}
