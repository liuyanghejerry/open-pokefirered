/* headless.c — run the mGBA Lua debug adapter without the GUI.
 *
 * mGBA 0.10's Scripting view is GUI-only (no CLI flag), and GUI automation
 * needs Accessibility/Screen-Recording grants this machine doesn't give.
 * libmgba from Homebrew ships the full scripting engine (lua linked in), so
 * this harness drives the same `struct mScriptContext` the GUI view uses:
 * boot the ROM headless, attach the core, load trace.lua, then RUN the
 * engine context (mScriptContextLoadFile only compiles; the top-level code
 * executes on run — the Qt ScriptingController does the same two-step).
 *
 * Build:
 *   clang tools/mgba/headless.c -o /tmp/mgba-headless \
 *     -I/opt/homebrew/include -L/opt/homebrew/lib -lmgba
 * Run (cwd = firered/tools/mgba so trace.lua's script_dir="." fallback
 * lands on the repo paths it expects):
 *   /tmp/mgba-headless <rom.gba> trace.lua
 */
#include <mgba/core/core.h>
#include <mgba/core/log.h>
#include <mgba/core/scripting.h>
#include <mgba/script/context.h>
#include <mgba-util/table.h>
#include <mgba-util/vfs.h>

#include <stdio.h>
#include <stdlib.h>

#include "field_raster.h"

struct mScriptFileInfo {
	const char* name;
	struct VFile* vf;
	struct mScriptEngineContext* context;
};

static void _findForFile(const char* key, void* value, void* user) {
	UNUSED(key);
	struct mScriptEngineContext* context = value;
	struct mScriptFileInfo* info = user;
	if (info->context) {
		return;
	}
	if (context->isScript(context, info->name, info->vf)) {
		info->context = context;
	}
}

static void _log(struct mLogger* log, int category, enum mLogLevel level, const char* format, va_list args) {
	UNUSED(log);
	UNUSED(category);
	(void) level;
	fprintf(stderr, "[mgba] ");
	vfprintf(stderr, format, args);
	fprintf(stderr, "\n");
}

static struct mLogger _logger = { .log = _log };

int main(int argc, char** argv) {
	if (argc < 3) {
		fprintf(stderr, "usage: %s <rom> <script.lua>\n", argv[0]);
		return 2;
	}
	mLogSetDefaultLogger(&_logger);

	struct mCore* core = mCoreFind(argv[1]);
	if (!core) {
		fprintf(stderr, "no core for %s\n", argv[1]);
		return 1;
	}
	core->init(core);
	mCoreInitConfig(core, "headless-trace");
	if (!mCoreLoadFile(core, argv[1])) {
		fprintf(stderr, "failed to load %s\n", argv[1]);
		return 1;
	}
	/* Attach the battery file (.sav) next to the ROM — without this the
	 * in-game SAVE has nowhere to write. */
	mCoreAutoloadSave(core);
	unsigned w, h;
	core->desiredVideoDimensions(core, &w, &h);
	color_t* video = malloc(w * h * BYTES_PER_PIXEL);
	core->setVideoBuffer(core, video, w);
	core->reset(core);
	if (!startFieldRaster(core, getenv("FIRERED_FIELD_RASTER"))) {
		fprintf(stderr, "cannot record field raster: check output path, BPRE v1.0 ROM and mGBA internal headers\n");
		return 1;
	}
	/* The adapter advances frames itself via emu:runFrame(); boot one frame
	 * so the bus is live before the script touches memory. */
	core->runFrame(core);

	struct mScriptContext ctx;
	mScriptContextInit(&ctx);
	mScriptContextAttachStdlib(&ctx);
	mScriptContextRegisterEngines(&ctx);
	mScriptContextAttachCore(&ctx, core);

	if (!mScriptContextLoadFile(&ctx, argv[2])) {
		fprintf(stderr, "no engine claimed %s\n", argv[2]);
		return 1;
	}

	/* LoadFile only compiled the script; run the engine context now. */
	struct mScriptFileInfo info = {
		.name = argv[2],
		.vf = VFileOpen(argv[2], O_RDONLY),
		.context = NULL,
	};
	if (!info.vf) {
		fprintf(stderr, "cannot reopen %s\n", argv[2]);
		return 1;
	}
	HashTableEnumerate(&ctx.engines, _findForFile, &info);
	if (!info.context) {
		fprintf(stderr, "script context vanished\n");
		return 1;
	}
	if (!info.context->run(info.context)) {
		fprintf(stderr, "lua error: %s\n", info.context->getError(info.context));
		return 1;
	}
	printf("script finished\n");

	info.vf->close(info.vf);
	mScriptContextDetachCore(&ctx);
	mScriptContextDeinit(&ctx);
	endFieldRaster();
	core->deinit(core);
	free(video);
	return 0;
}
