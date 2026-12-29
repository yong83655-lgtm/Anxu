import { start, seed } from './runner.mjs';
import assert from 'node:assert/strict';

// Test the desktop frontend's command contract without touching a user's SQLite workspace.
await start(4289, async ({ page, loc, click, shot }) => {
  await page.addInitScript((data) => {
    const legacy = data.files[2];
    legacy.managed = false;
    legacy.path = 'C:\\资料\\' + legacy.name;
    let body = JSON.stringify(data),
      revision = 3;
    const copy = {
      path: 'C:\\工作区\\library\\a\\' + legacy.name,
      name: legacy.name,
      size: legacy.size,
      managed: true,
      updated: Date.now(),
    };
    window.calls = [];
    window.isTauri = true;
    window.__TAURI_INTERNALS__ = {
      metadata: { currentWindow: { label: 'main' }, currentWebview: { label: 'main', windowLabel: 'main' } },
      transformCallback: () => 0,
      invoke: async (command, args) => {
        window.calls.push({ command, args });
        if (command === 'load') return { body, revision,root:'D:\\工作\\案序'};
        if (command === 'save') {
          if (args.revision !== revision) throw Error('revision mismatch');
          body = args.body;
          return ++revision;
        }
        if (command === 'preview') return { text: '示例预览' };
        if (command === 'import_reference') {
          if (args.path !== legacy.path) throw Error('path mismatch');
          return copy;
        }
        if (command === 'upload')
          return {
            items: [{ ...copy, name: '参考说明.txt', path: 'C:\\工作区\\library\\b\\参考说明.txt' }],
            failures: [],
          };
        if (['open_document','open_storage', 'reveal', 'plugin:event|listen'].includes(command)) return 1;
        throw Error('unexpected command ' + command);
      },
    };
  }, seed);
  await page.reload();
  await loc('.titlebar button').first().waitFor();
  await shot('desktop04');
  await click('设置');await shot('settings05');await page.getByTitle('打开数据目录').click();await page.keyboard.press('Escape');

  await click('资料库');
  await loc('.fileName').filter({ hasText: '场地布置' }).click();
  await click('转为本地副本');
  await loc('dialog')
    .getByText(/本地副本 ·/)
    .waitFor();
  await click('打开文件');
  await loc('dialog').getByText('在文件夹中显示').click();
  await page.keyboard.press('Escape');
  await click('上传资料');
  await loc('.fileRow').filter({ hasText: '参考说明.txt' }).waitFor();
  await click('工作台');
  await click('资料库');
  await shot('desktopLib04');
  const calls = await page.evaluate(() => window.calls);
  const save = calls.filter((c) => c.command === 'save');
  assert.equal(calls.find(c=>c.command==='open_storage').args.folder,'data');
  assert.equal(save.length, 2);
  const stored = JSON.parse(save.at(-1).args.body);
  const f = stored.files.find((f) => f.id === 'f1');
  assert(f.managed);
  assert.equal(stored.todos[1].fileIds[0], f.id);
  for (const cmd of ['reveal', 'open_document'])
    assert.equal(calls.find((c) => c.command === cmd).args.path, f.path);
  assert.equal(stored.files.length, seed.files.length + 1);
  assert.equal(await loc('.error').count(), 0);
  await click('待办');
  await click('日历');
  const slot = loc('.hourGrid>div:nth-child(5) .slot');
  await slot.nth(18).click();
  await loc('.slotEditor .big').fill('仅用回车保存');
  await page.keyboard.press('Enter');
  await loc('.timed').filter({ hasText: '仅用回车保存' }).waitFor();
});
