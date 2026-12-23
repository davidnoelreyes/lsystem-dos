#!/usr/bin/env python3
import hashlib
import json
import zipfile
import configparser
import io
import tkinter as tk
from tkinter import ttk, filedialog, messagebox
from pathlib import Path

try:
    from PIL import Image
    HAS_PIL = True
except ImportError:
    HAS_PIL = False


def sha256_file(p: Path) -> str:
    h = hashlib.sha256()
    with open(p, 'rb') as f:
        for c in iter(lambda: f.read(65536), b''):
            h.update(c)
    return h.hexdigest()


def make_appinfo(meta: dict) -> bytes:
    cfg = configparser.ConfigParser()
    cfg['app'] = {k: str(v) for k, v in meta.items() if v is not None}
    buf = io.StringIO()
    cfg.write(buf)
    return buf.getvalue().encode('utf-8')


def convert_icon_48x48(icon_path: Path, dest_png: Path):
    if not HAS_PIL:
        raise RuntimeError(
            "Falta la librería 'Pillow' para redimensionar iconos a 48x48.\n"
            "Instálala ejecutando: pip install pillow"
        )
    with Image.open(icon_path) as img:
        img = img.convert("RGBA")
        img_resized = img.resize((48, 48), Image.Resampling.NEAREST)
        dest_png.parent.mkdir(parents=True, exist_ok=True)
        img_resized.save(dest_png, format="PNG")


def build_package(
    src_dir: str,
    pkg_id: str,
    name: str,
    version: str,
    category: str,
    arch: str,
    install_dir: str,
    executable: str,
    args_str: str,
    icon_src: str,
    catalog_file: str,
    out_dir: str,
    icons_out_dir: str,
):
    src = Path(src_dir)
    if not src.is_dir():
        raise ValueError(f"La carpeta origen no existe:\n{src}")

    if not pkg_id or not name or not version or not install_dir or not executable:
        raise ValueError("Los campos ID, Nombre, Versión, Directorio de instalación y Ejecutable son obligatorios.")

    outdir = Path(out_dir)
    outdir.mkdir(parents=True, exist_ok=True)

    zip_name = f"{pkg_id}-{version}.zip"
    zip_path = outdir / zip_name

    icon_arc_name = ""
    icon_url = ""
    public_icon_path = None
    icon_path = Path(icon_src) if icon_src.strip() else None

    if icon_path:
        if not icon_path.is_file():
            raise ValueError(f"El archivo de icono no existe:\n{icon_path}")
        icon_arc_name = "ICON.PNG"
        icons_dir = Path(icons_out_dir)
        icons_dir.mkdir(parents=True, exist_ok=True)
        public_icon_name = f"{pkg_id}.png"
        public_icon_path = icons_dir / public_icon_name
        convert_icon_48x48(icon_path, public_icon_path)
        icon_url = f"/icons/{public_icon_name}"

    meta = {
        "id": pkg_id,
        "name": name,
        "version": version,
        "category": category,
        "arch": arch,
        "install_dir": install_dir,
        "executable": executable,
        "args": args_str,
    }
    if icon_arc_name:
        meta["icon"] = icon_arc_name

    with zipfile.ZipFile(zip_path, 'w', compression=zipfile.ZIP_STORED, allowZip64=False) as z:
        z.writestr('APPINFO.INI', make_appinfo(meta))
        if public_icon_path and icon_arc_name:
            z.write(public_icon_path, icon_arc_name)
        for p in sorted(src.rglob('*')):
            if p.is_file():
                arc = p.relative_to(src).as_posix()
                if arc.upper() in ('APPINFO.INI', icon_arc_name.upper()):
                    continue
                z.write(p, arc)

    size = zip_path.stat().st_size
    sha = sha256_file(zip_path)

    catalog_path = Path(catalog_file)
    cat = {"name": "L-SYSTEM DOS Store", "version": 1, "packages": []}
    if catalog_path.exists():
        cat = json.loads(catalog_path.read_text(encoding='utf-8'))

    entry = dict(meta)
    entry["size_bytes"] = size
    entry["sha256"] = sha
    entry["download_url"] = f"/packages/{zip_name}"
    if icon_url:
        entry["icon_url"] = icon_url

    cat['packages'] = [p for p in cat.get('packages', []) if p.get('id') != pkg_id]
    cat['packages'].append(entry)
    catalog_path.parent.mkdir(parents=True, exist_ok=True)
    catalog_path.write_text(json.dumps(cat, indent=2, ensure_ascii=False) + "\n", encoding='utf-8')

    return zip_path, size, sha


class PackagerGUI(tk.Tk):
    def __init__(self):
        super().__init__()
        self.title("L-SYSTEM DOS Store — Empaquetador")
        self.resizable(False, False)
        self.configure(padx=14, pady=14)

        self.vars = {
            "src_dir": tk.StringVar(),
            "id": tk.StringVar(),
            "name": tk.StringVar(),
            "version": tk.StringVar(value="1.0"),
            "category": tk.StringVar(value="Juegos"),
            "arch": tk.StringVar(value="emu86"),
            "install_dir": tk.StringVar(value="C:\\GAMES\\"),
            "executable": tk.StringVar(),
            "args": tk.StringVar(),
            "icon": tk.StringVar(),
            "catalog": tk.StringVar(value="public/catalog.json"),
            "outdir": tk.StringVar(value="public/packages"),
            "icons_outdir": tk.StringVar(value="public/icons"),
            "delete_files": tk.BooleanVar(value=True),
        }

        self._build_ui()
        self._refresh_catalog_list()

    def _build_ui(self):
        frm = ttk.Frame(self)
        frm.grid(row=0, column=0, sticky="nsew")

        row = 0
        row = self._add_path_row(frm, row, "Carpeta origen (juego/app):", self.vars["src_dir"], self._browse_src)
        row = self._add_entry_row(frm, row, "ID del paquete (ej. heretic):", self.vars["id"])
        row = self._add_entry_row(frm, row, "Nombre visible:", self.vars["name"])
        row = self._add_entry_row(frm, row, "Versión:", self.vars["version"])
        row = self._add_combo_row(frm, row, "Categoría:", self.vars["category"], ["Juegos", "Aplicaciones", "Herramientas", "Internet", "Multimedia"])
        row = self._add_combo_row(frm, row, "Arquitectura:", self.vars["arch"], ["emu86", "djgpp_pm"])
        row = self._add_entry_row(frm, row, "Directorio instalación DOS:", self.vars["install_dir"])
        row = self._add_exe_row(frm, row, "Ejecutable principal:", self.vars["executable"])
        row = self._add_entry_row(frm, row, "Argumentos (opcional):", self.vars["args"])
        row = self._add_path_row(frm, row, "Icono (auto 48x48 PNG):", self.vars["icon"], self._browse_icon)

        ttk.Separator(frm, orient="horizontal").grid(row=row, column=0, columnspan=3, sticky="ew", pady=8)
        row += 1

        row = self._add_path_row(frm, row, "Archivo catalog.json:", self.vars["catalog"], self._browse_catalog)
        row = self._add_path_row(frm, row, "Carpeta salida ZIP:", self.vars["outdir"], lambda: self._browse_dir(self.vars["outdir"]))
        row = self._add_path_row(frm, row, "Carpeta salida Iconos:", self.vars["icons_outdir"], lambda: self._browse_dir(self.vars["icons_outdir"]))

        btn_frame = ttk.Frame(frm)
        btn_frame.grid(row=row, column=0, columnspan=3, pady=(10, 6), sticky="e")

        ttk.Button(btn_frame, text="Limpiar", command=self._clear).pack(side="left", padx=(0, 8))
        ttk.Button(btn_frame, text="Empaquetar y Registrar", command=self._run).pack(side="left")
        row += 1

        # Sección: Gestión del catálogo existente
        cat_box = ttk.LabelFrame(frm, text="Paquetes registrados en catalog.json", padding=8)
        cat_box.grid(row=row, column=0, columnspan=3, sticky="ew", pady=(6, 6))
        row += 1

        cols = ("id", "name", "version", "category")
        self.tree = ttk.Treeview(cat_box, columns=cols, show="headings", height=5)
        self.tree.heading("id", text="ID")
        self.tree.heading("name", text="Nombre")
        self.tree.heading("version", text="Versión")
        self.tree.heading("category", text="Categoría")

        self.tree.column("id", width=110)
        self.tree.column("name", width=180)
        self.tree.column("version", width=70, anchor="center")
        self.tree.column("category", width=110)
        self.tree.grid(row=0, column=0, columnspan=2, sticky="ew")

        scroll = ttk.Scrollbar(cat_box, orient="vertical", command=self.tree.yview)
        self.tree.configure(yscrollcommand=scroll.set)
        scroll.grid(row=0, column=2, sticky="ns")

        cat_actions = ttk.Frame(cat_box)
        cat_actions.grid(row=1, column=0, columnspan=3, sticky="ew", pady=(6, 0))

        ttk.Checkbutton(
            cat_actions,
            text="Borrar también archivos (.zip y .png)",
            variable=self.vars["delete_files"],
        ).pack(side="left")

        ttk.Button(cat_actions, text="Eliminar seleccionado", command=self._delete_selected).pack(side="right", padx=(6, 0))
        ttk.Button(cat_actions, text="Recargar lista", command=self._refresh_catalog_list).pack(side="right")

        self.log_box = tk.Text(frm, height=4, width=68, state="disabled", bg="#1e1e1e", fg="#d4d4d4", font=("Monospace", 9))
        self.log_box.grid(row=row, column=0, columnspan=3, pady=(4, 0))

    def _add_entry_row(self, parent, row, label, var):
        ttk.Label(parent, text=label).grid(row=row, column=0, sticky="w", pady=2, padx=(0, 8))
        ttk.Entry(parent, textvariable=var, width=42).grid(row=row, column=1, columnspan=2, sticky="ew", pady=2)
        return row + 1

    def _add_combo_row(self, parent, row, label, var, values):
        ttk.Label(parent, text=label).grid(row=row, column=0, sticky="w", pady=2, padx=(0, 8))
        cb = ttk.Combobox(parent, textvariable=var, values=values, width=40)
        cb.grid(row=row, column=1, columnspan=2, sticky="ew", pady=2)
        return row + 1

    def _add_path_row(self, parent, row, label, var, cmd):
        ttk.Label(parent, text=label).grid(row=row, column=0, sticky="w", pady=2, padx=(0, 8))
        ttk.Entry(parent, textvariable=var, width=34).grid(row=row, column=1, sticky="ew", pady=2)
        ttk.Button(parent, text="Examinar...", command=cmd, width=11).grid(row=row, column=2, padx=(6, 0), pady=2)
        return row + 1

    def _add_exe_row(self, parent, row, label, var):
        ttk.Label(parent, text=label).grid(row=row, column=0, sticky="w", pady=2, padx=(0, 8))
        ttk.Entry(parent, textvariable=var, width=34).grid(row=row, column=1, sticky="ew", pady=2)
        ttk.Button(parent, text="Elegir EXE", command=self._browse_exe, width=11).grid(row=row, column=2, padx=(6, 0), pady=2)
        return row + 1

    def _browse_src(self):
        d = filedialog.askdirectory(title="Seleccionar carpeta origen del programa")
        if d:
            self.vars["src_dir"].set(d)
            folder_name = Path(d).name
            clean_id = "".join(c.lower() for c in folder_name if c.isalnum() or c in "-_")[:16]
            if not self.vars["id"].get():
                self.vars["id"].set(clean_id)
            if not self.vars["name"].get():
                self.vars["name"].set(folder_name.capitalize())
            dos_dir = clean_id.upper()[:8] or "APP"
            self.vars["install_dir"].set(f"C:\\GAMES\\{dos_dir}")

    def _browse_exe(self):
        initial = self.vars["src_dir"].get() or "."
        f = filedialog.askopenfilename(
            title="Seleccionar ejecutable dentro de la carpeta origen",
            initialdir=initial,
            filetypes=[("Ejecutables DOS", "*.exe *.EXE *.com *.COM *.bat *.BAT"), ("Todos", "*.*")],
        )
        if f:
            src = self.vars["src_dir"].get()
            if src and Path(f).is_relative_to(Path(src)):
                self.vars["executable"].set(Path(f).relative_to(Path(src)).as_posix())
            else:
                self.vars["executable"].set(Path(f).name)

    def _browse_icon(self):
        f = filedialog.askopenfilename(
            title="Seleccionar icono (se convertirá a 48x48 PNG)",
            filetypes=[("Imágenes e iconos", "*.png *.PNG *.ico *.ICO *.bmp *.BMP *.jpg *.JPG *.webp *.WEBP"), ("Todos", "*.*")],
        )
        if f:
            self.vars["icon"].set(f)

    def _browse_catalog(self):
        f = filedialog.asksaveasfilename(
            title="Seleccionar o crear catalog.json",
            defaultextension=".json",
            filetypes=[("JSON", "*.json")],
        )
        if f:
            self.vars["catalog"].set(f)
            self._refresh_catalog_list()

    def _browse_dir(self, var):
        d = filedialog.askdirectory(title="Seleccionar carpeta de destino")
        if d:
            var.set(d)

    def _log(self, text: str):
        self.log_box.configure(state="normal")
        self.log_box.insert("end", text + "\n")
        self.log_box.see("end")
        self.log_box.configure(state="disabled")

    def _clear(self):
        for k in ("src_dir", "id", "name", "executable", "args", "icon"):
            self.vars[k].set("")
        self.vars["version"].set("1.0")
        self.vars["install_dir"].set("C:\\GAMES\\")

    def _refresh_catalog_list(self):
        for item in self.tree.get_children():
            self.tree.delete(item)

        catalog_path = Path(self.vars["catalog"].get().strip())
        if not catalog_path.is_file():
            return

        try:
            cat = json.loads(catalog_path.read_text(encoding="utf-8"))
            for pkg in cat.get("packages", []):
                self.tree.insert(
                    "",
                    "end",
                    values=(
                        pkg.get("id", ""),
                        pkg.get("name", ""),
                        pkg.get("version", ""),
                        pkg.get("category", ""),
                    ),
                )
        except Exception as e:
            self._log(f"ERROR leyendo catálogo: {e}")

    def _delete_selected(self):
        selected = self.tree.selection()
        if not selected:
            messagebox.showwarning("Sin selección", "Selecciona un paquete de la lista para eliminar.")
            return

        values = self.tree.item(selected[0], "values")
        pkg_id = values[0]
        pkg_name = values[1]

        if not messagebox.askyesno("Confirmar eliminación", f"¿Eliminar '{pkg_name}' ({pkg_id}) del catálogo?"):
            return

        catalog_path = Path(self.vars["catalog"].get().strip())
        if not catalog_path.is_file():
            messagebox.showerror("Error", f"No existe el archivo:\n{catalog_path}")
            return

        try:
            cat = json.loads(catalog_path.read_text(encoding="utf-8"))
            packages = cat.get("packages", [])
            target_pkg = next((p for p in packages if p.get("id") == pkg_id), None)

            if not target_pkg:
                messagebox.showerror("Error", f"No se encontró '{pkg_id}' en el catálogo.")
                return

            cat["packages"] = [p for p in packages if p.get("id") != pkg_id]
            catalog_path.write_text(json.dumps(cat, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

            removed_files = []
            if self.vars["delete_files"].get():
                dl_url = target_pkg.get("download_url", "")
                if dl_url:
                    zip_file = Path(self.vars["outdir"].get().strip()) / Path(dl_url).name
                    if zip_file.is_file():
                        zip_file.unlink()
                        removed_files.append(zip_file.name)

                icon_url = target_pkg.get("icon_url", "")
                if icon_url:
                    icon_file = Path(self.vars["icons_outdir"].get().strip()) / Path(icon_url).name
                    if icon_file.is_file():
                        icon_file.unlink()
                        removed_files.append(icon_file.name)

            self._refresh_catalog_list()
            extra = f" | Archivos borrados: {', '.join(removed_files)}" if removed_files else ""
            self._log(f"ELIMINADO {pkg_id} del catálogo{extra}")
        except Exception as e:
            self._log(f"ERROR al eliminar: {e}")
            messagebox.showerror("Error", str(e))

    def _run(self):
        try:
            zip_path, size, sha = build_package(
                src_dir=self.vars["src_dir"].get().strip(),
                pkg_id=self.vars["id"].get().strip(),
                name=self.vars["name"].get().strip(),
                version=self.vars["version"].get().strip(),
                category=self.vars["category"].get().strip(),
                arch=self.vars["arch"].get().strip(),
                install_dir=self.vars["install_dir"].get().strip(),
                executable=self.vars["executable"].get().strip(),
                args_str=self.vars["args"].get().strip(),
                icon_src=self.vars["icon"].get().strip(),
                catalog_file=self.vars["catalog"].get().strip(),
                out_dir=self.vars["outdir"].get().strip(),
                icons_out_dir=self.vars["icons_outdir"].get().strip(),
            )
            msg = f"OK {zip_path} | size={size} bytes | sha256={sha[:16]}..."
            self._log(msg)
            self._clear()
            self._refresh_catalog_list()
            messagebox.showinfo("Paquete creado", f"Paquete generado correctamente:\n\n{zip_path}\nTamaño: {size} bytes")
        except Exception as e:
            self._log(f"ERROR: {e}")
            messagebox.showerror("Error", str(e))


if __name__ == "__main__":
    app = PackagerGUI()
    app.mainloop()


