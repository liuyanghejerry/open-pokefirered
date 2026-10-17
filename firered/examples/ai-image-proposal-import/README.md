# Import a PNG into its AI image proposal

Each image request now has its own PNG input and import button. The request snapshot supplies the name, description, purpose, frame grid and target pixel dimensions; users do not retype them in the generic upload form. Imported originals remain image drafts and can then be opened in the pixel editor.

The browser test mocks only the model proposal and HTTP import transport. The import transport executes the real `studio_images.import_draft` against a temporary directory. It checks invalid PNG rejection with no files, independent requests and exact metadata, then imports the OW through the actual pixel UI as nine 16×32 indexed frames. No model/image generation or content-save request is made. The PNG is a geometric test fixture, not AI artwork. Screenshots were inspected.

Reproduce: `PLAYWRIGHT_MODULE=/tmp/firered-studio-browser/node_modules/playwright node firered/tools/test_studio_image_proposal_import_browser.cjs`.

Image draft backend tests: 5 passed. Existing ImageGen connection browser regression passed. The local API provider remains unconfigured; this change does not make web generation available without credentials.

Batch follow-up: the browser first reproduced a single visible card after importing two requests. The proposal now retains all imported IDs, including both versions when a request is reimported. The expanded test sees three cards, selects the latest OW version and verifies nine 16×32 frames in the real pixel editor. See `batch-browser-results.json` and `batch-versions.png`.
