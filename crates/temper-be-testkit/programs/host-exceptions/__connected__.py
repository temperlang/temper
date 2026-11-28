class _connected:
    def host_fails(n: int) -> int:
        raise RuntimeError("host io failed") from OSError("disk full")
