type PromiseHandler = {
  resolve: (value: string | PromiseLike<string>) => void;
  reject: () => void;
};

export class ConfirmDialogProvider {
  public isOpened = $state(false);
  public title = $state('Dialog');
  public description = $state('Dialog description');
  dialogClosedPromiseHandler: PromiseHandler | null = $state(null);

  public async openConfirmDialog(title: string, description: string): Promise<string> {
    const prom: Promise<string> = new Promise((resolve, reject) => {
      this.dialogClosedPromiseHandler?.reject();
      this.dialogClosedPromiseHandler = { resolve, reject };
    });

    this.title = title;
    this.description = description;
    this.isOpened = true;

    return await prom;
  }

  // onAnswer handler
  public onAnswer(button: string) {
    this.dialogClosedPromiseHandler?.resolve(button);
    this.dialogClosedPromiseHandler = null;
  }
}
