#!/usr/bin/env python3
import argparse
import http.server
import json
import os
import re
import ssl
import threading
import webbrowser
from collections import defaultdict
from functools import partial
from pathlib import Path


class StoreHandler(http.server.SimpleHTTPRequestHandler):
    log_callback = None

    def log_message(self, format, *args):
        msg = f"[{self.address_string()}] {format % args}"
        if callable(self.log_callback):
            self.log_callback(msg)
        else:
            super().log_message(format, *args)

    def end_headers(self):
        self.send_header("Accept-Ranges", "bytes")
        self.send_header("Access-Control-Allow-Origin", "*")
        if self.path.split("?")[0].endswith(".json"):
            self.send_header("Cache-Control", "no-store, no-cache, must-revalidate, max-age=0")
        else:
            self.send_header("Cache-Control", "public, max-age=3600")
        super().end_headers()

    def list_directory(self, path):
        self.send_error(403, "Directory listing disabled")
        return None

    def send_head(self):
        range_header = self.headers.get("Range")
        if not range_header:
            return super().send_head()

        path = self.translate_path(self.path)
        if os.path.isdir(path) or not os.path.exists(path):
            return super().send_head()

        m = re.match(r"bytes=(\d+)-(\d*)", range_header)
        if not m:
            return super().send_head()

        file_size = os.path.getsize(path)
        start = int(m.group(1))
        end = int(m.group(2)) if m.group(2) else file_size - 1

        if start >= file_size or start > end:
            self.send_error(416, "Requested Range Not Satisfiable")
            return None

        end = min(end, file_size - 1)
        length = end - start + 1

        f = open(path, "rb")
        f.seek(start)

        self.send_response(206)
        self.send_header("Content-Type", self.guess_type(path))
        self.send_header("Content-Range", f"bytes {start}-{end}/{file_size}")
        self.send_header("Content-Length", str(length))
        self.end_headers()
        self._range_remaining = length
        return f

    def copyfile(self, source, outputfile):
        remaining = getattr(self, "_range_remaining", None)
        if remaining is None:
            return super().copyfile(source, outputfile)

        bufsize = 65536
        while remaining > 0:
            chunk = source.read(min(bufsize, remaining))
            if not chunk:
                break
            outputfile.write(chunk)
            remaining -= len(chunk)
        self._range_remaining = None


def create_httpd(host: str, port: int, serve_dir: Path, use_https: bool, cert: str, key: str, log_cb=None):
    serve_dir.mkdir(parents=True, exist_ok=True)

    class CustomHandler(StoreHandler):
        log_callback = staticmethod(log_cb) if log_cb else None

    handler = partial(CustomHandler, directory=str(serve_dir))
    httpd = http.server.ThreadingHTTPServer((host, port), handler)

    if use_https:
        if not cert or not key:
            raise ValueError("Debes indicar --cert y --key cuando usas --https")
        ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        ctx.load_cert_chain(cert, key)
        httpd.socket = ctx.wrap_socket(httpd.socket, server_side=True)

    return httpd


def format_size(num_bytes: int) -> str:
    if num_bytes < 1024:
        return f"{num_bytes} B"
    if num_bytes < 1024 * 1024:
        return f"{num_bytes / 1024:.1f} KB"
    return f"{num_bytes / (1024 * 1024):.2f} MB"


def normalize_category(raw: str) -> str:
    val = (raw or "").strip()
    if not val:
        return "Sin categoría"
    mapping = {
        "games": "Juegos",
        "juegos": "Juegos",
        "apps": "Aplicaciones",
        "aplicaciones": "Aplicaciones",
        "tools": "Herramientas",
        "herramientas": "Herramientas",
        "internet": "Internet",
        "multimedia": "Multimedia",
    }
    return mapping.get(val.lower(), val.capitalize())


def launch_gui(args):
    import tkinter as tk
    from tkinter import ttk, filedialog, messagebox

    class StoreServerGUI(tk.Tk):
        def __init__(self):
            super().__init__()
            self.title("L-SYSTEM DOS Store — Servidor y Vista Previa")
            self.geometry("780x650")
            self.minsize(700, 540)
            self.configure(padx=12, pady=12)

            self.httpd = None
            self.server_thread = None
            self.icon_refs = []

            self.vars = {
                "host": tk.StringVar(value=args.host),
                "port": tk.StringVar(value=str(args.port)),
                "dir": tk.StringVar(value=str(Path(args.dir).resolve())),
                "https": tk.BooleanVar(value=args.https),
                "cert": tk.StringVar(value=args.cert),
                "key": tk.StringVar(value=args.key),
                "filter_cat": tk.StringVar(value="Todas"),
                "group_by_cat": tk.BooleanVar(value=True),
            }

            self._build_ui()
            self.refresh_catalog_preview()
            self.protocol("WM_DELETE_WINDOW", self._on_close)

        def _build_ui(self):
            # Panel superior: Configuración y control del servidor
            srv_frame = ttk.LabelFrame(self, text="Control del Servidor HTTP/HTTPS", padding=8)
            srv_frame.pack(fill="x", pady=(0, 8))

            row1 = ttk.Frame(srv_frame)
            row1.pack(fill="x", pady=2)

            ttk.Label(row1, text="Host:").pack(side="left")
            ttk.Entry(row1, textvariable=self.vars["host"], width=14).pack(side="left", padx=(4, 10))

            ttk.Label(row1, text="Puerto:").pack(side="left")
            ttk.Entry(row1, textvariable=self.vars["port"], width=7).pack(side="left", padx=(4, 10))

            ttk.Label(row1, text="Carpeta:").pack(side="left")
            ttk.Entry(row1, textvariable=self.vars["dir"], width=28).pack(side="left", padx=(4, 4), fill="x", expand=True)
            ttk.Button(row1, text="...", width=3, command=self._browse_dir).pack(side="left")

            row2 = ttk.Frame(srv_frame)
            row2.pack(fill="x", pady=(6, 0))

            self.btn_toggle = ttk.Button(row2, text="▶ Iniciar Servidor", command=self.toggle_server)
            self.btn_toggle.pack(side="left", padx=(0, 8))

            self.status_lbl = ttk.Label(row2, text="● Detenido", foreground="#cc3333", font=("Sans", 9, "bold"))
            self.status_lbl.pack(side="left", padx=(0, 12))

            ttk.Button(row2, text="Abrir catalog.json en navegador", command=self._open_browser).pack(side="right")

            # Panel central: Vista previa visual de los paquetes con sus iconos
            prev_frame = ttk.LabelFrame(self, text="Vista previa de paquetes en catalog.json", padding=8)
            prev_frame.pack(fill="both", expand=True, pady=(0, 8))

            bar = ttk.Frame(prev_frame)
            bar.pack(fill="x", pady=(0, 6))

            ttk.Label(bar, text="Filtrar categoría:").pack(side="left")
            self.cat_combo = ttk.Combobox(
                bar,
                textvariable=self.vars["filter_cat"],
                state="readonly",
                width=18,
                values=["Todas"],
            )
            self.cat_combo.pack(side="left", padx=(4, 10))
            self.cat_combo.bind("<<ComboboxSelected>>", self._on_category_change)

            ttk.Checkbutton(
                bar,
                text="Agrupar por categoría",
                variable=self.vars["group_by_cat"],
                command=self.refresh_catalog_preview,
            ).pack(side="left", padx=(0, 10))

            self.summary_lbl = ttk.Label(bar, text="0 paquetes")
            self.summary_lbl.pack(side="left")

            ttk.Button(bar, text="↻ Actualizar", command=self.refresh_catalog_preview).pack(side="right")

            # Barra de pestañas rápidas de categorías
            self.cat_tabs_frame = ttk.Frame(prev_frame)
            self.cat_tabs_frame.pack(fill="x", pady=(0, 6))

            # Contenedor con scroll para tarjetas de apps
            canvas_wrap = ttk.Frame(prev_frame)
            canvas_wrap.pack(fill="both", expand=True)

            self.canvas = tk.Canvas(canvas_wrap, bg="#1b1f24", highlightthickness=1, highlightbackground="#333333")
            scrollbar = ttk.Scrollbar(canvas_wrap, orient="vertical", command=self.canvas.yview)
            self.cards_frame = tk.Frame(self.canvas, bg="#1b1f24")

            self.cards_frame.bind(
                "<Configure>",
                lambda _e: self.canvas.configure(scrollregion=self.canvas.bbox("all")),
            )
            self.canvas_window = self.canvas.create_window((0, 0), window=self.cards_frame, anchor="nw")
            self.canvas.bind("<Configure>", self._on_canvas_resize)
            self.canvas.configure(yscrollcommand=scrollbar.set)

            self.canvas.pack(side="left", fill="both", expand=True)
            scrollbar.pack(side="right", fill="y")

            self.canvas.bind_all("<MouseWheel>", lambda e: self.canvas.yview_scroll(int(-1 * (e.delta / 120)), "units"))
            self.canvas.bind_all("<Button-4>", lambda _e: self.canvas.yview_scroll(-1, "units"))
            self.canvas.bind_all("<Button-5>", lambda _e: self.canvas.yview_scroll(1, "units"))

            # Panel inferior: Logs HTTP
            log_frame = ttk.LabelFrame(self, text="Registro de peticiones HTTP", padding=6)
            log_frame.pack(fill="x")

            self.log_box = tk.Text(log_frame, height=5, state="disabled", bg="#141414", fg="#cccccc", font=("Monospace", 9))
            self.log_box.pack(fill="x")

        def _on_category_change(self, _event=None):
            self.canvas.yview_moveto(0)
            self.refresh_catalog_preview()

        def _select_category(self, cat_name: str):
            self.vars["filter_cat"].set(cat_name)
            self.canvas.yview_moveto(0)
            self.refresh_catalog_preview()

        def _on_canvas_resize(self, event):
            self.canvas.itemconfig(self.canvas_window, width=event.width)

        def _browse_dir(self):
            d = filedialog.askdirectory(title="Seleccionar carpeta pública de la tienda")
            if d:
                self.vars["dir"].set(d)
                self.refresh_catalog_preview()

        def _log(self, msg: str):
            def append():
                self.log_box.configure(state="normal")
                self.log_box.insert("end", msg + "\n")
                self.log_box.see("end")
                self.log_box.configure(state="disabled")

            self.after(0, append)

        def toggle_server(self):
            if self.httpd is not None:
                self._stop_server()
            else:
                self._start_server()

        def _start_server(self):
            try:
                host = self.vars["host"].get().strip() or "0.0.0.0"
                port = int(self.vars["port"].get().strip())
                serve_dir = Path(self.vars["dir"].get().strip()).resolve()
                use_https = self.vars["https"].get()

                self.httpd = create_httpd(
                    host=host,
                    port=port,
                    serve_dir=serve_dir,
                    use_https=use_https,
                    cert=self.vars["cert"].get().strip(),
                    key=self.vars["key"].get().strip(),
                    log_cb=self._log,
                )
                self.server_thread = threading.Thread(target=self.httpd.serve_forever, daemon=True)
                self.server_thread.start()

                proto = "https" if use_https else "http"
                self.status_lbl.configure(text=f"● Activo en {proto}://{host}:{port}", foreground="#2e9e44")
                self.btn_toggle.configure(text="■ Detener Servidor")
                self._log(f"Servidor iniciado en {proto}://{host}:{port} -> {serve_dir}")
            except Exception as e:
                self.httpd = None
                messagebox.showerror("Error al iniciar servidor", str(e))

        def _stop_server(self):
            if self.httpd:
                self.httpd.shutdown()
                self.httpd.server_close()
                self.httpd = None
                self.status_lbl.configure(text="● Detenido", foreground="#cc3333")
                self.btn_toggle.configure(text="▶ Iniciar Servidor")
                self._log("Servidor detenido.")

        def _open_browser(self):
            host = self.vars["host"].get().strip()
            if host in ("0.0.0.0", ""):
                host = "127.0.0.1"
            port = self.vars["port"].get().strip() or "8080"
            proto = "https" if self.vars["https"].get() else "http"
            webbrowser.open(f"{proto}://{host}:{port}/catalog.json")

        def _make_fallback_icon(self):
            img = tk.PhotoImage(width=48, height=48)
            img.put("#2d333b", to=(0, 0, 48, 48))
            img.put("#58a6ff", to=(1, 1, 47, 2))
            img.put("#58a6ff", to=(1, 46, 47, 47))
            img.put("#58a6ff", to=(1, 1, 2, 47))
            img.put("#58a6ff", to=(46, 1, 47, 47))
            return img

        def _render_package_card(self, parent, serve_dir: Path, pkg: dict, cat_display: str):
            card = tk.Frame(parent, bg="#252a32", bd=1, relief="solid", padx=10, pady=8)
            card.pack(fill="x", padx=8, pady=4)

            icon_rel = pkg.get("icon_url", "").lstrip("/")
            icon_path = serve_dir / icon_rel if icon_rel else None
            photo = None
            icon_status = "Sin icono"

            if icon_path and icon_path.is_file():
                try:
                    photo = tk.PhotoImage(file=str(icon_path))
                    icon_status = f"Icono OK ({photo.width()}x{photo.height()})"
                except Exception:
                    photo = None
                    icon_status = "Error al leer PNG"

            if photo is None:
                photo = self._make_fallback_icon()

            self.icon_refs.append(photo)

            icon_lbl = tk.Label(card, image=photo, bg="#14171c", width=52, height=52, relief="groove")
            icon_lbl.pack(side="left", padx=(0, 12))

            info = tk.Frame(card, bg="#252a32")
            info.pack(side="left", fill="both", expand=True)

            title_row = tk.Frame(info, bg="#252a32")
            title_row.pack(fill="x")

            name = pkg.get("name", pkg.get("id", "Sin nombre"))
            ver = pkg.get("version", "?")
            arch = pkg.get("arch", "-")

            tk.Label(
                title_row,
                text=f"{name}  v{ver}",
                bg="#252a32",
                fg="#ffffff",
                font=("Sans", 10, "bold"),
            ).pack(side="left")

            tk.Label(
                title_row,
                text=f"[{cat_display} · {arch}]",
                bg="#252a32",
                fg="#58a6ff",
                font=("Sans", 9, "bold"),
            ).pack(side="right")

            exe = pkg.get("executable", "")
            install_dir = pkg.get("install_dir", "")
            args_txt = f" {pkg['args']}" if pkg.get("args") else ""
            tk.Label(
                info,
                text=f"ID: {pkg.get('id', '')}  |  Destino: {install_dir}\\{exe}{args_txt}",
                bg="#252a32",
                fg="#c9d1d9",
                font=("Monospace", 8),
                anchor="w",
            ).pack(fill="x", pady=(2, 0))

            dl_rel = pkg.get("download_url", "").lstrip("/")
            zip_path = serve_dir / dl_rel if dl_rel else None
            zip_ok = bool(zip_path and zip_path.is_file())
            size_str = format_size(pkg.get("size_bytes", 0))
            zip_status = f"ZIP OK ({size_str})" if zip_ok else "ZIP FALTANTE"
            zip_color = "#3fb950" if zip_ok else "#f85149"

            tk.Label(
                info,
                text=f"{zip_status}  ·  {icon_status}",
                bg="#252a32",
                fg=zip_color,
                font=("Sans", 8, "bold"),
                anchor="w",
            ).pack(fill="x", pady=(2, 0))

        def refresh_catalog_preview(self):
            for w in self.cards_frame.winfo_children():
                w.destroy()
            for w in self.cat_tabs_frame.winfo_children():
                w.destroy()
            self.icon_refs.clear()

            serve_dir = Path(self.vars["dir"].get().strip())
            catalog_path = serve_dir / "catalog.json"

            if not catalog_path.is_file():
                self.summary_lbl.configure(text="No se encontró catalog.json")
                tk.Label(
                    self.cards_frame,
                    text=f"No existe:\n{catalog_path}",
                    bg="#1b1f24",
                    fg="#aaaaaa",
                    pady=24,
                ).pack(fill="x")
                return

            try:
                data = json.loads(catalog_path.read_text(encoding="utf-8"))
            except Exception as e:
                self.summary_lbl.configure(text="Error en JSON")
                tk.Label(self.cards_frame, text=f"Error leyendo catalog.json:\n{e}", bg="#1b1f24", fg="#ff6b6b", pady=20).pack()
                return

            packages = data.get("packages", [])

            # Agrupar paquetes normalizando categoría
            grouped = defaultdict(list)
            for pkg in packages:
                cat_norm = normalize_category(pkg.get("category", ""))
                grouped[cat_norm].append(pkg)

            categories = sorted(grouped.keys())
            all_options = ["Todas"] + categories
            self.cat_combo["values"] = all_options

            selected_cat = self.vars["filter_cat"].get()
            if selected_cat not in all_options:
                selected_cat = "Todas"
                self.vars["filter_cat"].set("Todas")

            # Dibujar botones rápidos de pestañas por categoría con contador
            btn_all_txt = f"Todas ({len(packages)})"
            btn_all = tk.Button(
                self.cat_tabs_frame,
                text=btn_all_txt,
                relief="sunken" if selected_cat == "Todas" else "raised",
                bg="#0067c0" if selected_cat == "Todas" else "#e1e4e8",
                fg="#ffffff" if selected_cat == "Todas" else "#1f2328",
                font=("Sans", 8, "bold"),
                padx=8,
                pady=2,
                command=lambda: self._select_category("Todas"),
            )
            btn_all.pack(side="left", padx=(0, 4))

            for cat_name in categories:
                is_active = selected_cat == cat_name
                b = tk.Button(
                    self.cat_tabs_frame,
                    text=f"{cat_name} ({len(grouped[cat_name])})",
                    relief="sunken" if is_active else "raised",
                    bg="#0067c0" if is_active else "#e1e4e8",
                    fg="#ffffff" if is_active else "#1f2328",
                    font=("Sans", 8, "bold"),
                    padx=8,
                    pady=2,
                    command=lambda c=cat_name: self._select_category(c),
                )
                b.pack(side="left", padx=(0, 4))

            # Filtrar paquetes a mostrar
            if selected_cat != "Todas":
                filtered = grouped.get(selected_cat, [])
            else:
                filtered = packages

            self.summary_lbl.configure(text=f"Mostrando {len(filtered)} de {len(packages)} paquetes")

            if not filtered:
                tk.Label(
                    self.cards_frame,
                    text="No hay paquetes para mostrar en esta categoría.",
                    bg="#1b1f24",
                    fg="#999999",
                    pady=24,
                ).pack(fill="x")
                return

            if selected_cat == "Todas" and self.vars["group_by_cat"].get():
                for cat_name in categories:
                    header = tk.Frame(self.cards_frame, bg="#161b22", pady=4, padx=10)
                    header.pack(fill="x", padx=8, pady=(10, 2))
                    tk.Label(
                        header,
                        text=f"▸ {cat_name.upper()} ({len(grouped[cat_name])})",
                        bg="#161b22",
                        fg="#58a6ff",
                        font=("Sans", 9, "bold"),
                        anchor="w",
                    ).pack(side="left")

                    for pkg in grouped[cat_name]:
                        self._render_package_card(self.cards_frame, serve_dir, pkg, cat_name)
            else:
                for pkg in filtered:
                    cat_disp = normalize_category(pkg.get("category", ""))
                    self._render_package_card(self.cards_frame, serve_dir, pkg, cat_disp)

        def _on_close(self):
            self._stop_server()
            self.destroy()

    app = StoreServerGUI()
    app.mainloop()


def main():
    ap = argparse.ArgumentParser(description="L-SYSTEM DOS Store HTTP Server")
    ap.add_argument("--host", default="0.0.0.0")
    ap.add_argument("--port", type=int, default=8080)
    ap.add_argument("--dir", default="public")
    ap.add_argument("--https", action="store_true")
    ap.add_argument("--cert", default="")
    ap.add_argument("--key", default="")
    ap.add_argument("--gui", action="store_true", help="Inicia en modo gráfico con vista previa de paquetes e iconos")
    ap.add_argument("--cli", action="store_true", help="Inicia en modo consola (por defecto)")
    args = ap.parse_args()

    if args.gui:
        launch_gui(args)
        return

    serve_dir = Path(args.dir).resolve()
    httpd = create_httpd(args.host, args.port, serve_dir, args.https, args.cert, args.key)
    print(f"Serving {serve_dir} on {args.host}:{args.port} https={args.https}")
    httpd.serve_forever()


if __name__ == "__main__":
    main()

