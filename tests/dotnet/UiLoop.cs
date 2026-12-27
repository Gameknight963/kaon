using Kaon;

internal static partial class Program
{
    // Opt-in real window tests. winit allows one event loop per process.
    private static void UiLoop(bool fail)
    {
        using Application app = new();
        using Window window = new(app, "Kaon async test", "<button>Waiting</button>");
        Element button = window.Document.QuerySelector("button")!;
        int ui = Environment.CurrentManagedThreadId;
        SynchronizationContext previous = new();
        SynchronizationContext? context = null;
        string order = "";
        bool finished = false;
        bool canceledRan = false;
        WeakReference? currentBatch = null;
        WeakReference? nextBatch = null;
        Exception posted = new FormatException("posted");
        Exception handled = new IOException("async handler");
        Exception unhandled = new ApplicationException("async action");

        void CheckUI()
        {
            Check(Environment.CurrentManagedThreadId == ui && app.IsRunning);
            Check(context != null && SynchronizationContext.Current == context);
        }

        void Observe(Kaon.UnhandledExceptionEventArgs args)
        {
            CheckUI();
            if (args.Exception == posted)
            {
                order += "P";
                args.Handled = true;
            }
            else if (args.Exception == handled)
            {
                args.Handled = true;
                app.UnhandledException -= Observe;
                app.Post(async () =>
                {
                    await Task.Delay(10);
                    CheckUI();
                    if (fail)
                    {
                        finished = true;
                        throw unhandled;
                    }

                    app.Post(() =>
                    {
                        // Cancel both a newly posted callback and its sibling
                        // already in the batch being dispatched.
                        nextBatch = QueueAction(app, () => canceledRan = true);
                        app.Quit();
                        Throws<InvalidOperationException>(() => app.Post(() => canceledRan = true));
                        finished = true;
                    });
                    currentBatch = QueueAction(app, () => canceledRan = true);
                });
            }
        }
        app.UnhandledException += Observe;

        button.Click += async (MouseEvent e) =>
        {
            CheckUI();
            e.PreventDefault();
            order += "A";
            await Task.Yield();
            CheckUI();
            Check(order == "APB" && e.Target == button && e.DefaultPrevented);
            Throws<InvalidOperationException>(e.PreventDefault);
            await Task.Run(() =>
            {
                Check(Environment.CurrentManagedThreadId != ui);
                Throws<InvalidOperationException>(() => button.TextContent = "wrong thread");
                app.Post(() =>
                {
                    CheckUI();
                    button.TextContent = "Posted";
                });
                context!.Send((object? state) =>
                {
                    CheckUI();
                    Check(button.TextContent == "Posted" && state == button);
                    button.TextContent = "Sent";
                }, button);
                Throws<FormatException>(() => context.Send((object? state) => throw posted, null));
            });
            await Task.Delay(20);
            CheckUI();
            Check(button.TextContent == "Sent");
            button.TextContent = "Finished";
            throw handled;
        };

        app.Post(() =>
        {
            context = SynchronizationContext.Current;
            CheckUI();
            Check(context != previous);
            Check(!button.DispatchEvent("click", cancelable: true));
            Check(order == "A");
        });
        app.Post(() => throw posted);
        Task.Run(() => app.Post(() => order += "B")).GetAwaiter().GetResult();
        Check(order == "");

        SynchronizationContext? original = SynchronizationContext.Current;
        SynchronizationContext.SetSynchronizationContext(previous);
        try
        {
            if (fail)
                Check(Throws<ApplicationException>(app.Run) == unhandled);
            else
                app.Run(window);
            Check(SynchronizationContext.Current == previous);
        }
        finally
        {
            SynchronizationContext.SetSynchronizationContext(original);
        }

        Check(finished && !canceledRan && window.IsClosed && !app.IsRunning);
        if (!fail)
        {
            GC.Collect();
            Check(!currentBatch!.IsAlive && !nextBatch!.IsAlive);
        }
        Throws<InvalidOperationException>(() => app.Post(() => canceledRan = true));
        // A captured await can complete after shutdown. Late continuations
        // must neither run on a pool thread nor throw from Post.
        app.Dispose();
        Task.Run(() => context!.Post((object? state) => canceledRan = true, null)).GetAwaiter().GetResult();
        Check(!canceledRan);
    }
}
