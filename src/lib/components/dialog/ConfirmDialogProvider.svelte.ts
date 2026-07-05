type PromiseHandler<T> = {
  resolve: (value: T | PromiseLike<T>) => void;
  reject: () => void;
};

export type ButtonIdType = 'OK' | 'Cancel';

export class ConfirmDialogProvider {
  public isOpened = $state(false);
  public title = $state('Dialog');
  public description = $state('Dialog description');
  dialogClosedPromiseHandler: PromiseHandler<ButtonIdType> | null = $state(null);

  public async openConfirmDialog(title: string, description: string): Promise<ButtonIdType> {
    const prom: Promise<ButtonIdType> = new Promise((resolve, reject) => {
      this.dialogClosedPromiseHandler?.reject();
      this.dialogClosedPromiseHandler = { resolve, reject };
    });

    this.title = title;
    this.description = description;
    this.isOpened = true;

    return await prom;
  }

  // onAnswer handler
  public onAnswer(button: ButtonIdType) {
    this.dialogClosedPromiseHandler?.resolve(button);
    this.dialogClosedPromiseHandler = null;
  }
}
