using System;
using System.Collections.Generic;
using TemperLang.Core;

namespace Locals;

internal class Hub<T>
{
    private readonly IList<Action<T>> handlers;

    public Hub()
    {
        this.handlers = new List<Action<T>>();
    }

    /// <param name="handler"><c>Handler&lt;T&gt;</c>: called with item; returns nothing.</param>
    public void OnAction(Action<T> handler)
    {
        this.handlers.Add(handler);
    }

    public void ActionPerformed(T item)
    {
        {
            int i = 0;
            while (i < this.handlers.Count)
            {
                Listed.Get(this.handlers, i)(item);
                i = i + 1;
            }
        }
    }
}
