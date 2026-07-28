import type { Snippet } from 'svelte';

type PromiseHandler<T> = {
  resolve: (value: T | PromiseLike<T>) => void;
  reject: () => void;
};

type Description<T> = { desc?: string } | { desc: Snippet<[]> } | { desc: Snippet<[T]>; data: T };
type DialogOptions<T> = { title?: string } & Description<T>;

// T = Button id union, such as 'OK' | 'Cancel'
export class AwaitableDialogProvider<T extends string> {
  public isOpened = $state(false);
  public title: string | null = $state(null);
  public description: string | Snippet<[unknown]> | null = $state(null);
  public data: unknown | null = $state(null);
  dialogClosedPromiseHandler: PromiseHandler<T> | null = $state(null);

  public async openDialog<V>(options: DialogOptions<V>): Promise<T> {
    const prom: Promise<T> = new Promise((resolve, reject) => {
      this.dialogClosedPromiseHandler?.reject();
      this.dialogClosedPromiseHandler = { resolve, reject };
    });

    this.title = options.title ?? null;
    this.description = options.desc as typeof this.description;
    this.data = 'data' in options ? options.data : null;

    this.isOpened = true;

    return await prom;
  }

  public async openDialogWithDesc<V>(description?: Description<V>['desc'], data?: V): Promise<T> {
    if (typeof description == 'string') {
      return await this.openDialog({
        desc: description
      });
    } else if (description == null || data == null) {
      return await this.openDialog({}); // Currently this short-hand can't accept no-arg snippet
    } else {
      return await this.openDialog({
        desc: description,
        data: data
      });
    }
  }

  // onAnswer handler
  public onAnswer(button: T) {
    this.dialogClosedPromiseHandler?.resolve(button);
    this.dialogClosedPromiseHandler = null;
  }
}
