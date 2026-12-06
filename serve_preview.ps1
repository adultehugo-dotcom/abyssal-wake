$ErrorActionPreference = "Stop"
$rootDir = Split-Path -Parent $MyInvocation.MyCommand.Path
$webDir = Join-Path $rootDir "web"
$assetsDir = Join-Path $rootDir "assets"

$csharpSource = @"
using System;
using System.IO;
using System.Net;
using System.Net.Sockets;
using System.Text;
using System.Threading;

public static class AbyssalWakeServer
{
    private static TcpListener _listener;
    private static string _webRoot;
    private static string _assetsRoot;
    private static volatile bool _running;

    public static int Start(string webDir, string assetsDir, int preferredPort)
    {
        _webRoot = Path.GetFullPath(webDir);
        _assetsRoot = Path.GetFullPath(assetsDir);

        int boundPort = -1;
        for (int port = preferredPort; port < preferredPort + 20; port++)
        {
            try
            {
                TcpListener candidate = new TcpListener(IPAddress.Loopback, port);
                candidate.Start(128);
                _listener = candidate;
                boundPort = port;
                break;
            }
            catch (SocketException)
            {
            }
        }

        if (boundPort < 0)
        {
            throw new InvalidOperationException("Aucun port local disponible entre 8080 et 8099.");
        }

        _running = true;
        ThreadPool.QueueUserWorkItem(new WaitCallback(AcceptLoop));
        return boundPort;
    }

    private static void AcceptLoop(object state)
    {
        while (_running)
        {
            try
            {
                TcpClient client = _listener.AcceptTcpClient();
                ThreadPool.QueueUserWorkItem(new WaitCallback(HandleClient), client);
            }
            catch
            {
                if (!_running) break;
            }
        }
    }

    private static void HandleClient(object obj)
    {
        TcpClient client = (TcpClient)obj;
        try
        {
            client.NoDelay = true;
            client.ReceiveTimeout = 10000;
            client.SendTimeout = 60000;

            using (NetworkStream net = client.GetStream())
            {
                string requestLine = ReadLineAscii(net);
                if (string.IsNullOrEmpty(requestLine))
                {
                    return;
                }

                // Drain HTTP request headers
                while (true)
                {
                    string hdr = ReadLineAscii(net);
                    if (hdr == null || hdr.Length == 0)
                    {
                        break;
                    }
                }

                string[] parts = requestLine.Split(' ');
                if (parts.Length < 2)
                {
                    return;
                }

                string method = parts[0].ToUpperInvariant();
                if (method != "GET" && method != "HEAD")
                {
                    WriteSimpleResponse(net, "405 Method Not Allowed", "Method Not Allowed");
                    return;
                }

                string rawTarget = parts[1];
                int qIdx = rawTarget.IndexOf('?');
                if (qIdx >= 0) rawTarget = rawTarget.Substring(0, qIdx);
                int hIdx = rawTarget.IndexOf('#');
                if (hIdx >= 0) rawTarget = rawTarget.Substring(0, hIdx);

                string urlPath = Uri.UnescapeDataString(rawTarget).Replace('\\', '/');
                if (urlPath == "/" || urlPath.Length == 0)
                {
                    urlPath = "/index.html";
                }

                string baseRoot = _webRoot;
                string relSubPath = urlPath.TrimStart('/');
                if (urlPath == "/assets" || urlPath.StartsWith("/assets/"))
                {
                    baseRoot = _assetsRoot;
                    relSubPath = urlPath.Length > 7 ? urlPath.Substring(7).TrimStart('/') : "";
                }

                string candidatePath = Path.GetFullPath(
                    Path.Combine(baseRoot, relSubPath.Replace('/', Path.DirectorySeparatorChar))
                );

                string basePrefix = baseRoot.EndsWith(Path.DirectorySeparatorChar.ToString())
                    ? baseRoot
                    : baseRoot + Path.DirectorySeparatorChar;

                if (!candidatePath.Equals(baseRoot, StringComparison.OrdinalIgnoreCase) &&
                    !candidatePath.StartsWith(basePrefix, StringComparison.OrdinalIgnoreCase))
                {
                    WriteSimpleResponse(net, "403 Forbidden", "Forbidden");
                    return;
                }

                if (Directory.Exists(candidatePath))
                {
                    candidatePath = Path.Combine(candidatePath, "index.html");
                }

                if (!File.Exists(candidatePath))
                {
                    WriteSimpleResponse(net, "404 Not Found", "Not Found");
                    return;
                }

                string mime = GetMimeType(Path.GetExtension(candidatePath));
                using (FileStream fs = new FileStream(candidatePath, FileMode.Open, FileAccess.Read, FileShare.ReadWrite))
                {
                    long len = fs.Length;
                    string headers = string.Format(
                        "HTTP/1.1 200 OK\r\n" +
                        "Content-Type: {0}\r\n" +
                        "Content-Length: {1}\r\n" +
                        "Cache-Control: no-cache\r\n" +
                        "Access-Control-Allow-Origin: *\r\n" +
                        "Connection: close\r\n\r\n",
                        mime,
                        len
                    );
                    byte[] headerBytes = Encoding.ASCII.GetBytes(headers);
                    net.Write(headerBytes, 0, headerBytes.Length);

                    if (method == "GET")
                    {
                        byte[] buf = new byte[65536];
                        int read;
                        while ((read = fs.Read(buf, 0, buf.Length)) > 0)
                        {
                            net.Write(buf, 0, read);
                        }
                    }
                    net.Flush();
                }
            }
        }
        catch
        {
        }
        finally
        {
            try { client.Close(); } catch { }
        }
    }

    private static string ReadLineAscii(Stream stream)
    {
        StringBuilder sb = new StringBuilder(128);
        while (true)
        {
            int b = stream.ReadByte();
            if (b < 0)
            {
                return sb.Length > 0 ? sb.ToString() : null;
            }
            if (b == '\n')
            {
                break;
            }
            if (b != '\r')
            {
                sb.Append((char)b);
                if (sb.Length > 8192) break;
            }
        }
        return sb.ToString();
    }

    private static void WriteSimpleResponse(NetworkStream net, string status, string body)
    {
        byte[] bodyBytes = Encoding.UTF8.GetBytes(body);
        string hdr = string.Format(
            "HTTP/1.1 {0}\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {1}\r\nConnection: close\r\n\r\n",
            status,
            bodyBytes.Length
        );
        byte[] hdrBytes = Encoding.ASCII.GetBytes(hdr);
        net.Write(hdrBytes, 0, hdrBytes.Length);
        net.Write(bodyBytes, 0, bodyBytes.Length);
        net.Flush();
    }

    private static string GetMimeType(string ext)
    {
        if (ext == null) return "application/octet-stream";
        switch (ext.ToLowerInvariant())
        {
            case ".html":
            case ".htm": return "text/html; charset=utf-8";
            case ".js":
            case ".mjs": return "text/javascript; charset=utf-8";
            case ".css": return "text/css; charset=utf-8";
            case ".wasm": return "application/wasm";
            case ".gz": return "application/octet-stream";
            case ".wesl":
            case ".wgsl":
            case ".txt":
            case ".md": return "text/plain; charset=utf-8";
            case ".ogg": return "audio/ogg";
            case ".wav": return "audio/wav";
            case ".ttf": return "font/ttf";
            case ".glb": return "model/gltf-binary";
            case ".gltf":
            case ".json": return "application/json";
            case ".png": return "image/png";
            case ".jpg":
            case ".jpeg": return "image/jpeg";
            default: return "application/octet-stream";
        }
    }
}
"@

Add-Type -TypeDefinition $csharpSource -Language CSharp

$port = [AbyssalWakeServer]::Start($webDir, $assetsDir, 8080)
$url = "http://localhost:$port"

Write-Host ""
Write-Host "==============================================================" -ForegroundColor Cyan
Write-Host "  ABYSSAL WAKE - Serveur WebAssembly Local Actif" -ForegroundColor Cyan
Write-Host "  URL : $url" -ForegroundColor Green
Write-Host "  (Gardez cette fenetre ouverte pendant votre session de jeu)" -ForegroundColor Gray
Write-Host "  Appuyez sur Ctrl+C ou fermez cette fenetre pour quitter." -ForegroundColor Gray
Write-Host "==============================================================" -ForegroundColor Cyan
Write-Host ""

if ($args -notcontains "--no-browser") {
    Start-Process $url | Out-Null
}

while ($true) {
    Start-Sleep -Seconds 1
}
