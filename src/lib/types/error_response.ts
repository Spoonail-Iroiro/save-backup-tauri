export type ErrorResponse = {
  kind: string;
  message: string;
};

export function isErrorResponse(err: unknown): err is ErrorResponse {
  return typeof err === 'object' && err !== null && 'kind' in err && 'message' in err;
}
