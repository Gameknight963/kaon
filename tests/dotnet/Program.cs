using System.Reflection;
using System.Runtime.CompilerServices;
using Kaon;

internal static partial class Program
{
    private static void Check(bool condition, [CallerArgumentExpression(nameof(condition))] string? message = null)
    {
        if (!condition)
            throw new Exception(message);
    }

    private static T Throws<T>(Action action) where T : Exception
    {
        try
        {
            action();
        }
        catch (T error)
        {
            return error;
        }
        throw new Exception($"Expected {typeof(T).Name}.");
    }

    [STAThread]
    private static int Main(string[] args)
    {
        try
        {
            if (args is ["--swatchbook"])
                UiSwatchbook();
            else if (args is ["--ui-navigation"])
                UiNavigation();
            else if (args is ["--ui-main"] or ["--ui-explicit"])
                UiLifetime(args[0] == "--ui-explicit");
            else if (args is ["--ui-forms"])
                UiForms();
            else if (args is ["--ui"] or ["--ui-error"])
                UiLoop(args[0] == "--ui-error");
            else
                Run();
            Console.WriteLine("Kaon .NET tests passed.");
            return 0;
        }
        catch (Exception error)
        {
            Console.Error.WriteLine(error);
            return 1;
        }
    }

    private static void Run()
    {
        using Application app = new();
        Throws<InvalidOperationException>(() => new Application());
        Throws<InvalidOperationException>(app.Quit);
        Throws<ArgumentNullException>(() => app.Post(null!));
        WeakReference pending = QueueAction(app);
        SynchronizationContext? previous = SynchronizationContext.Current;
        Lifecycle(app);
        Navigation(app);
        Check(!app.IsRunning && SynchronizationContext.Current == previous);
        GC.Collect();
        Check(pending.IsAlive);
        using Window window = new(app, "Kaon 🪟", "<!doctype html><main id='root'></main>");
        Document document = window.Document;

        Tree(document);
        Dom(document);
        Forms(app);
        Selectors(app);
        BuiltInEvents(document);
        Events(document);
        Exceptions(app, document);
        Lifetime(app, document);

        EventListener last = document.Body.AddEventListener("final", (Event e) => { });
        app.Dispose();
        GC.Collect();
        Check(!pending.IsAlive);
        Throws<ObjectDisposedException>(() => app.Post(() => { }));
        Check(app.IsDisposed && window.IsClosed && last.IsDisposed);
        Throws<ObjectDisposedException>(() => document.CreateElement("div"));
        Throws<ObjectDisposedException>(app.Run);
    }

    [MethodImpl(MethodImplOptions.NoInlining)]
    private static WeakReference QueueAction(Application app, Action? callback = null)
    {
        Action action = () => callback?.Invoke();
        app.Post(action);
        return new WeakReference(action);
    }

    private static void Dom(Document document)
    {
        Element root = document.GetElementById("root")!;
        Check(document.DocumentElement.Parent == null);
        Check(document.Body.Parent == document.DocumentElement);
        Check(document.Body.QuerySelector("main") == root);
        Check(document.QuerySelector("#root") == root && root.Parent == document.Body);
        Check(document.GetElementById("absent") == null && root.QuerySelector("main") == null);

        Element label = document.CreateElement("LABEL");
        Check(label.NodeType == NodeType.Element && label.TagName == "label" && label.Parent == null);
        label.SetAttribute("id", "価格");
        label.SetAttribute("disabled", "");
        Check(label.GetAttribute("disabled") == "" && label.HasAttribute("disabled"));
        label.RemoveAttribute("disabled");
        Check(!label.HasAttribute("disabled") && label.GetAttribute("disabled") == null);
        root.AppendChild(label);
        Check(document.GetElementById("価格") == label);

        Text text = document.CreateTextNode("€");
        label.AppendChild(text);
        Check(text.NodeType == NodeType.Text && text.Parent == label && root.TextContent == "€");
        foreach (int length in new int[] { 0, 255, 256, 4096 })
        {
            string value = new string('a', length);
            if (length > 256)
                value += "🧪 語";
            text.TextContent = value;
            label.SetAttribute("DATA-value", value);
            Check(label.TextContent == value && label.GetAttribute("data-value") == value);
        }

        Throws<ArgumentException>(() => label.TextContent = "a\0b");
        Throws<ArgumentException>(() => label.SetAttribute("bad name", "test"));
        Throws<ArgumentException>(() => document.CreateElement("1bad"));
        Throws<ArgumentException>(() => label.AppendChild(root));
        Throws<InvalidOperationException>(() => text.AppendChild(label));
        using Window other = new(document.Window.Application, "Another window");
        Throws<ArgumentException>(() => other.Document.Body.AppendChild(label));
        Task.Run(() => Throws<InvalidOperationException>(() => text.TextContent = "wrong thread")).GetAwaiter().GetResult();

        label.Remove();
        Check(label.Parent == null && text.IsValid && text.Parent == label);
        root.AppendChild(label);
        label.TextContent = "replacement";
        Check(text.IsValid && text.Parent == null && root.TextContent == "replacement");
        text.Destroy();
        Throws<ObjectDisposedException>(() => text.TextContent = "");
        label.Destroy();
        Check(!label.IsValid);
        Throws<ObjectDisposedException>(() => label.GetAttribute("id"));
    }

    private static void BuiltInEvents(Document document)
    {
        Element target = document.CreateElement("div");
        foreach (EventInfo info in typeof(Node).GetEvents())
        {
            string type = info.Name switch
            {
                nameof(Node.DoubleClick) => "dblclick",
                nameof(Node.Focused) => "focus",
                nameof(Node.Blurred) => "blur",
                nameof(Node.Resetting) => "reset",
                nameof(Node.Submitting) => "submit",
                _ => info.Name.ToLowerInvariant()
            };
            int calls = 0;
            Action<Event> handler = (Event e) =>
            {
                ++calls;
                Check(e.Type == type && e.GetType() == info.EventHandlerType!.GenericTypeArguments[0]);
            };
            info.AddEventHandler(target, handler);
            target.DispatchEvent(type);
            info.RemoveEventHandler(target, handler);
            target.DispatchEvent(type);
            Check(calls == 1, info.Name);
        }
        target.Destroy();
    }

    private static void Events(Document document)
    {
        Element parent = document.CreateElement("section");
        Element button = document.CreateElement("button");
        parent.AppendChild(button);
        document.Body.AppendChild(parent);
        object payload = new();
        string order = "";
        MouseEvent? saved = null;

        using EventListener capture = parent.AddEventListener("click", (Event e) =>
        {
            Check(e is MouseEvent && e.Type == "click" && e.Phase == EventPhase.Capture);
            Check(e.Target == button && e.CurrentTarget == parent && e.Data == payload);
            Check(e.Cancelable && e.Bubbles && !e.DefaultPrevented);
            order += "C";
        }, capture: true);
        void OnClick(MouseEvent e)
        {
            Check(e.Target == button && e.CurrentTarget == button && e.Phase == EventPhase.Target);
            Check(e.Button == -1 && e.ClientX == 0 && e.ClientY == 0);
            e.PreventDefault();
            saved = e;
            order += "T";
        }
        button.Click += OnClick;
        using EventListener second = button.AddEventListener("click", (Event e) =>
        {
            Check(e.DefaultPrevented);
            order += "S";
        });
        button.Click += OnClick;
        button.Click -= OnClick;
        parent.Click += (MouseEvent e) =>
        {
            Check(e.Phase == EventPhase.Bubble && e.Target == button && e.CurrentTarget == parent);
            Check(e.DefaultPrevented && e.Data == payload);
            order += "B";
        };
        Check(!button.DispatchEvent("click", payload, bubbles: true, cancelable: true));
        Check(order == "CTSB");
        Check(saved!.DefaultPrevented && saved.Data == payload);
        Throws<InvalidOperationException>(saved.PreventDefault);
        Throws<InvalidOperationException>(saved.StopPropagation);
        Throws<InvalidOperationException>(saved.StopImmediatePropagation);

        capture.Dispose();
        second.Dispose();
        button.Click -= OnClick;
        button.Click -= OnClick;
        Check(button.DispatchEvent("click") && order == "CTSB");

        parent.AddEventListener("custom:δ", (Event e) => order += "!");
        button.AddEventListener("custom:δ", (Event e) =>
        {
            e.PreventDefault();
            Check(!e.DefaultPrevented);
            e.StopPropagation();
            order += "1";
        });
        button.AddEventListener("custom:δ", (Event e) =>
        {
            e.StopImmediatePropagation();
            order += "2";
        });
        button.AddEventListener("custom:δ", (Event e) => order += "!");
        Check(button.DispatchEvent("custom:δ", bubbles: true));
        Check(button.DispatchEvent("CUSTOM:δ", bubbles: true));
        Check(order == "CTSB12");

        parent.Destroy();
        Check(saved.Target == button && !saved.Target.IsValid && saved.Type == "click");
    }

    private static void Exceptions(Application app, Document document)
    {
        Element node = document.CreateElement("div");
        Exception expected = new FormatException("from handler");
        int calls = 0;
        node.AddEventListener("inner", (Event e) => throw expected);
        node.AddEventListener("inner", (Event e) => ++calls);
        Check(Throws<FormatException>(() => node.DispatchEvent("inner")) == expected && calls == 0);

        object outer = new();
        node.AddEventListener("outer", (Event e) =>
        {
            Check(e.Data == outer);
            Check(Throws<FormatException>(() => node.DispatchEvent("inner", new object())) == expected);
        });
        node.AddEventListener("outer", (Event e) => Check(e.Data == outer));
        Check(node.DispatchEvent("outer", outer));

        void Observe(Kaon.UnhandledExceptionEventArgs args)
        {
            Check(args.Exception == expected);
            args.Handled = true;
        }
        app.UnhandledException += Observe;
        Check(node.DispatchEvent("inner") && calls == 1);
        app.UnhandledException -= Observe;

        void Fail(Kaon.UnhandledExceptionEventArgs args) => throw new IOException();
        app.UnhandledException += Fail;
        AggregateException aggregate = Throws<AggregateException>(() => node.DispatchEvent("inner"));
        Check(aggregate.InnerExceptions[0] == expected && aggregate.InnerExceptions[1] is IOException);
        app.UnhandledException -= Fail;

        // An observer may itself dispatch an event. A failure there must not
        // call the same observer recursively.
        int reports = 0;
        void DispatchFromObserver(Kaon.UnhandledExceptionEventArgs args)
        {
            if (++reports == 1)
                node.DispatchEvent("inner");
        }
        app.UnhandledException += DispatchFromObserver;
        Throws<AggregateException>(() => node.DispatchEvent("inner"));
        app.UnhandledException -= DispatchFromObserver;
        Check(reports == 1);
        node.Destroy();
    }

    // Keep the test's temporary strong references off the stack during GC.
    [MethodImpl(MethodImplOptions.NoInlining)]
    private static (WeakReference Listener, WeakReference State) Subscribe(Element element)
    {
        object state = new();
        element.Click += (MouseEvent e) => GC.KeepAlive(state);
        EventListener listener = element.AddEventListener("ping", static (Event e) => e.CurrentTarget.TextContent = "pong");
        return (new WeakReference(listener), new WeakReference(state));
    }

    private static void Lifetime(Application app, Document document)
    {
        Element parent = document.CreateElement("div");
        Element child = document.CreateElement("span");
        parent.AppendChild(child);
        (WeakReference listenerRef, WeakReference state) = Subscribe(child);
        child.Remove();
        GC.Collect();
        Check(listenerRef.IsAlive && state.IsAlive);
        child.DispatchEvent("ping");
        Check(child.TextContent == "pong");
        parent.AppendChild(child);
        parent.TextContent = "new children";
        GC.Collect();
        Check(listenerRef.IsAlive && state.IsAlive && child.Parent == null);
        child.Destroy();
        GC.Collect();
        Check(!listenerRef.IsAlive && !state.IsAlive);

        int calls = 0;
        EventListener? self = null;
        self = parent.AddEventListener("nested", (Event e) =>
        {
            if (++calls == 1)
                parent.DispatchEvent("nested");
            else
                self!.Dispose();
        });
        parent.DispatchEvent("nested");
        parent.DispatchEvent("nested");
        Check(self.IsDisposed && calls == 2);
        self.Dispose();

        // The active registration has ended, but its native cleanup is deferred
        // until this callback returns. Disposing it now must be harmless.
        EventListener? removing = null;
        removing = parent.AddEventListener("remove", (Event e) =>
        {
            parent.Destroy();
            removing!.Dispose();
        });
        parent.DispatchEvent("remove");
        Check(removing.IsDisposed && !parent.IsValid);

        using Window temp = new(app, "Temporary");
        Element detached = temp.Document.CreateElement("div");
        EventListener listener = detached.AddEventListener("noop", (Event e) => { }, capture: true);
        temp.Dispose();
        Check(!detached.IsValid && listener.IsDisposed);
        listener.Dispose();
        Throws<ObjectDisposedException>(() => detached.DispatchEvent("noop"));
        Throws<ObjectDisposedException>(() => detached.AddEventListener("noop", (Event e) => { }));
    }
}
