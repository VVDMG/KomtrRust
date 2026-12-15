using System;
using System.Diagnostics;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Windows.Forms;
using Microsoft.Win32;

internal static class InstallerProgram
{
    private const string AppVersion = "0.2.0";

    [STAThread]
    private static void Main()
    {
        Application.EnableVisualStyles();
        Application.SetCompatibleTextRenderingDefault(false);
        Application.Run(new SetupForm(AppVersion));
    }
}

internal sealed class SetupForm : Form
{
    private readonly string version;
    private readonly string installDirectory;
    private readonly string applicationPath;
    private readonly string iconPath;
    private readonly Label statusLabel;
    private readonly Button actionButton;
    private bool installed;

    internal SetupForm(string appVersion)
    {
        version = appVersion;
        installDirectory = Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
            "Programs",
            "Komtr");
        applicationPath = Path.Combine(installDirectory, "KomtrWindows.exe");
        iconPath = Path.Combine(installDirectory, "Komtr-Chip.ico");

        Text = "Komtr Setup";
        StartPosition = FormStartPosition.CenterScreen;
        FormBorderStyle = FormBorderStyle.FixedDialog;
        MaximizeBox = false;
        MinimizeBox = true;
        ShowIcon = true;
        Icon = System.Drawing.Icon.ExtractAssociatedIcon(Application.ExecutablePath);
        ClientSize = new System.Drawing.Size(500, 300);
        BackColor = System.Drawing.Color.FromArgb(239, 239, 242);
        Font = new System.Drawing.Font("Segoe UI", 9F);

        Label brand = new Label();
        brand.Text = "Komtr";
        brand.Font = new System.Drawing.Font("Segoe UI", 22F, System.Drawing.FontStyle.Regular);
        brand.ForeColor = System.Drawing.Color.FromArgb(22, 24, 29);
        brand.Location = new System.Drawing.Point(30, 25);
        brand.AutoSize = true;
        Controls.Add(brand);

        Label headline = new Label();
        headline.Text = "Install Komtr for Windows";
        headline.Font = new System.Drawing.Font("Segoe UI", 12F, System.Drawing.FontStyle.Bold);
        headline.ForeColor = System.Drawing.Color.FromArgb(22, 24, 29);
        headline.Location = new System.Drawing.Point(32, 82);
        headline.AutoSize = true;
        Controls.Add(headline);

        Label description = new Label();
        description.Text = "A live view of your PC's CPU, memory, drives and graphics.";
        description.ForeColor = System.Drawing.Color.FromArgb(78, 88, 105);
        description.Location = new System.Drawing.Point(32, 113);
        description.Size = new System.Drawing.Size(430, 22);
        Controls.Add(description);

        Label locationTitle = new Label();
        locationTitle.Text = "Install for this Windows account";
        locationTitle.Font = new System.Drawing.Font("Segoe UI", 9F, System.Drawing.FontStyle.Bold);
        locationTitle.ForeColor = System.Drawing.Color.FromArgb(78, 88, 105);
        locationTitle.Location = new System.Drawing.Point(32, 162);
        locationTitle.AutoSize = true;
        Controls.Add(locationTitle);

        Label location = new Label();
        location.Text = installDirectory;
        location.ForeColor = System.Drawing.Color.FromArgb(126, 134, 148);
        location.Location = new System.Drawing.Point(32, 184);
        location.Size = new System.Drawing.Size(430, 22);
        location.AutoEllipsis = true;
        Controls.Add(location);

        statusLabel = new Label();
        statusLabel.Text = "Creates Start menu and desktop shortcuts. No administrator access is needed.";
        statusLabel.ForeColor = System.Drawing.Color.FromArgb(126, 134, 148);
        statusLabel.Location = new System.Drawing.Point(32, 226);
        statusLabel.Size = new System.Drawing.Size(300, 42);
        Controls.Add(statusLabel);

        actionButton = new Button();
        actionButton.Text = "Install";
        actionButton.Size = new System.Drawing.Size(120, 38);
        actionButton.Location = new System.Drawing.Point(345, 232);
        actionButton.FlatStyle = FlatStyle.Flat;
        actionButton.BackColor = System.Drawing.Color.FromArgb(22, 24, 29);
        actionButton.ForeColor = System.Drawing.Color.White;
        actionButton.FlatAppearance.BorderSize = 0;
        actionButton.Click += OnActionClicked;
        Controls.Add(actionButton);

        AcceptButton = actionButton;
    }

    private void OnActionClicked(object sender, EventArgs e)
    {
        if (installed)
        {
            try
            {
                Process.Start(new ProcessStartInfo(applicationPath)
                {
                    WorkingDirectory = installDirectory,
                    UseShellExecute = true
                });
                Close();
            }
            catch (Exception error)
            {
                MessageBox.Show(this, error.Message, "Komtr could not open", MessageBoxButtons.OK, MessageBoxIcon.Error);
            }
            return;
        }

        actionButton.Enabled = false;
        statusLabel.Text = "Installing Komtr…";
        try
        {
            InstallApplication();
            installed = true;
            statusLabel.Text = "Komtr is installed. You can open it now or from the shortcuts.";
            actionButton.Text = "Open Komtr";
            actionButton.Enabled = true;
        }
        catch (Exception error)
        {
            statusLabel.Text = "Installation could not finish.";
            actionButton.Text = "Try again";
            actionButton.Enabled = true;
            MessageBox.Show(this, error.Message, "Komtr installation failed", MessageBoxButtons.OK, MessageBoxIcon.Error);
        }
    }

    private void InstallApplication()
    {
        Directory.CreateDirectory(installDirectory);
        using (Stream source = Assembly.GetExecutingAssembly().GetManifestResourceStream("KomtrWindows.exe"))
        {
            if (source == null)
            {
                throw new InvalidOperationException("The Komtr application is missing from this setup file.");
            }
            using (FileStream destination = new FileStream(applicationPath, FileMode.Create, FileAccess.Write, FileShare.None))
            {
                source.CopyTo(destination);
            }
        }

        CopyEmbeddedResource("Komtr.ico", iconPath);

        string uninstallerPath = Path.Combine(installDirectory, "Uninstall-Komtr.ps1");
        using (Stream source = Assembly.GetExecutingAssembly().GetManifestResourceStream("Uninstall-Komtr.ps1"))
        {
            if (source == null)
            {
                throw new InvalidOperationException("The uninstaller is missing from this setup file.");
            }
            using (StreamReader reader = new StreamReader(source))
            using (StreamWriter writer = new StreamWriter(uninstallerPath, false, new System.Text.UTF8Encoding(false)))
            {
                writer.Write(reader.ReadToEnd());
            }
        }

        string startMenuDirectory = Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.Programs),
            "Komtr");
        Directory.CreateDirectory(startMenuDirectory);
        CreateShortcut(Path.Combine(startMenuDirectory, "Komtr.lnk"));
        CreateShortcut(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.DesktopDirectory), "Komtr.lnk"));
        RegisterUninstaller(uninstallerPath);
    }

    private void CopyEmbeddedResource(string resourceName, string destinationPath)
    {
        using (Stream source = Assembly.GetExecutingAssembly().GetManifestResourceStream(resourceName))
        {
            if (source == null)
            {
                throw new InvalidOperationException("The Komtr icon is missing from this setup file.");
            }
            using (FileStream destination = new FileStream(destinationPath, FileMode.Create, FileAccess.Write, FileShare.None))
            {
                source.CopyTo(destination);
            }
        }
    }

    private void CreateShortcut(string shortcutPath)
    {
        Type shellType = Type.GetTypeFromProgID("WScript.Shell");
        if (shellType == null)
        {
            throw new InvalidOperationException("Windows could not create the Komtr shortcut.");
        }

        object shell = Activator.CreateInstance(shellType);
        object shortcut = null;
        try
        {
            shortcut = shellType.InvokeMember(
                "CreateShortcut",
                BindingFlags.InvokeMethod,
                null,
                shell,
                new object[] { shortcutPath });
            Type shortcutType = shortcut.GetType();
            shortcutType.InvokeMember("TargetPath", BindingFlags.SetProperty, null, shortcut, new object[] { applicationPath });
            shortcutType.InvokeMember("WorkingDirectory", BindingFlags.SetProperty, null, shortcut, new object[] { installDirectory });
            shortcutType.InvokeMember("IconLocation", BindingFlags.SetProperty, null, shortcut, new object[] { iconPath + ",0" });
            shortcutType.InvokeMember("Description", BindingFlags.SetProperty, null, shortcut, new object[] { "Komtr Windows system monitor" });
            shortcutType.InvokeMember("Save", BindingFlags.InvokeMethod, null, shortcut, null);
        }
        finally
        {
            if (shortcut != null && Marshal.IsComObject(shortcut)) Marshal.FinalReleaseComObject(shortcut);
            if (Marshal.IsComObject(shell)) Marshal.FinalReleaseComObject(shell);
        }
    }

    private void RegisterUninstaller(string uninstallerPath)
    {
        string keyPath = @"Software\Microsoft\Windows\CurrentVersion\Uninstall\Komtr";
        string powershellPath = Path.Combine(
            Environment.GetFolderPath(Environment.SpecialFolder.System),
            @"WindowsPowerShell\v1.0\powershell.exe");
        string command = "\"" + powershellPath + "\" -NoProfile -ExecutionPolicy Bypass -File \"" + uninstallerPath + "\"";
        int sizeKb = (int)Math.Ceiling(new FileInfo(applicationPath).Length / 1024.0);

        using (RegistryKey key = Registry.CurrentUser.CreateSubKey(keyPath))
        {
            if (key == null) throw new InvalidOperationException("Windows could not register the Komtr uninstaller.");
            key.SetValue("DisplayName", "Komtr");
            key.SetValue("DisplayVersion", version);
            key.SetValue("Publisher", "Komtr");
            key.SetValue("InstallLocation", installDirectory);
            key.SetValue("DisplayIcon", iconPath);
            key.SetValue("UninstallString", command);
            key.SetValue("EstimatedSize", sizeKb, RegistryValueKind.DWord);
            key.SetValue("NoModify", 1, RegistryValueKind.DWord);
            key.SetValue("NoRepair", 1, RegistryValueKind.DWord);
        }
    }
}
