type PromiseHandler<T> = {
  resolve: (value: T | PromiseLike<T>) => void;
  reject: () => void;
};

// export type ButtonIdType = 'OK' | 'Cancel';

// T = Button id union, such as 'OK' | 'Cancel'
export class AwaitableDialogProvider<T extends string> {
  public isOpened = $state(false);
  public title: string | null = $state(null);
  public description: string | null = $state(null);
  dialogClosedPromiseHandler: PromiseHandler<T> | null = $state(null);

  public async openDialog(title?: string, description?: string): Promise<T> {
    const prom: Promise<T> = new Promise((resolve, reject) => {
      this.dialogClosedPromiseHandler?.reject();
      this.dialogClosedPromiseHandler = { resolve, reject };
    });

    this.title = title ?? null;
    this.description = description ?? null;
    this.isOpened = true;

    return await prom;
  }

  public async openDialogWithDesc(description?: string): Promise<T> {
    return await this.openDialog(undefined, description);
  }

  // onAnswer handler
  public onAnswer(button: T) {
    this.dialogClosedPromiseHandler?.resolve(button);
    this.dialogClosedPromiseHandler = null;
  }
}
