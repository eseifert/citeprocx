$(top_builddir)/rust/release-package/libciteprocx_ffi.a:
	cd $(srcdir)/../.. && $(CARGO) rustc --package citeprocx-ffi --locked --profile release-package --crate-type staticlib --target-dir $(top_builddir)/rust
