from concurrent.futures import Future as _Future


class _connected:
    def host_fails(n: int) -> int:
        raise RuntimeError("host io failed") from OSError("disk full")

    def host_broken() -> "_Future[int]":
        broken: "_Future[int]" = _Future()
        broken.set_exception(RuntimeError("host promise broken"))
        return broken
