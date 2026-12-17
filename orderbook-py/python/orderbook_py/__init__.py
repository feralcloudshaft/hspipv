# 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
"""High-performance, lock-free limit order book for Python (backed by OrderBook-rs)."""

from orderbook_py._orderbook import (
    OrderBook,
    __version__,
    new_order_id,
)

__all__ = [
    "OrderBook",
    "__version__",
    "new_order_id",
]
