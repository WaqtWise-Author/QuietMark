> تحديث: تم اختيار Quiet Mark والموافقة على حذف الأنظمة الأربع. تم تنفيذ الحذف في مسودة reader-core؛ راجع READER-CORE-NOTES.md وملف Context الحالي. الاقتراحات والنتائج التالية تخص المراجعة السابقة.

# مراجعة التنظيف السابقة — سجل تاريخي

التاريخ: 20 نوفمبر 2026. الأساس: النسخة المسلّمة **v0.50.0**.
هذه مراجعة وتنظيف محافظ؛ الاسم والإصدار وبيانات الناشر لم تتغير بعد.

## اقتراحات الاسم

| الاسم | المعنى المناسب للمشروع |
|---|---|
| **Markleaf** | يجمع Markdown بورقة الكتاب؛ الترشيح الأول لقارئ كتب Markdown. |
| **Quiet Pages** | صفحات هادئة؛ مناسب للقراءة وFull Screen. |
| **PageFlow** | سهولة القراءة والتنقل بين الصفحات والأقسام. |
| **ReadSpace** | مساحة مخصصة للقراءة. |
| **Margin — هامش** | اسم بسيط مرتبط بالكتب والهوامش. |

الأسماء اقتراحات إبداعية؛ لم يُفحص توافرها أو حجزها.

## ما تم تنظيفه

تم التحقق من المراجع في Rust وTypeScript والواجهات النصية المستدعاة من Rust
والـCSS وأيقونات البناء. لم نعتمد على غياب import واحد باعتباره دليلًا كافيًا.

| الجزء | التغيير والدليل |
|---|---|
| زر Full Width القديم | حذف `AppState::toggle_content_full_width`؛ لم يعد له أي مستدعٍ بعد حذف زر الواجهة. بقيت حالة العرض المحفوظة و`content_uses_full_width()` والـCSS المشترك لأن Full Screen يستخدمها. |
| أيقونات الزر | حذف `ViewportNarrow` و`ViewportWide` من enum وتحويل الأسماء و`frontend/icons.json`؛ لا استخدام آخر في Rust أو JavaScript. |
| TypeScript | حذف واجهة `SearchResult` غير المستعملة ودالة `peekCurrentElement` التي لا يستدعيها التطبيق أو الاختبارات ولا ينشرها `window.QuietMark`. بيانات البحث الفعلية و`getCurrentElement` باقيان. |
| نصوص الواجهة | حذف 12 مفتاحًا بلا مراجع: نصّي زر Full Width القديم، وعناوين Help وبعض نصوص قوائم App/Help/Dock التي لم يعد لها تنفيذ. مفاتيح القوائم الفعلية بقيت. |
| CSS | حذف المحددات `breadcrumb-trail` و`lens-menu-item` و`viewer-controls` و`lens-menu-stop` و`lens-menu-action` بعد التحقق من عدم إنشائها في المسارات الحالية. بقية قواعد تباعد الأيقونات بقيت. |
| اعتماد زائد | حذف اعتماد `tracing` المباشر من `quietmark-mcp`؛ لا استخدام له في كود الحزمة. حدّث Cargo ملف القفل، دون تغيير نسخ الاعتمادات. قد يبقى tracing اعتمادًا غير مباشر لدى حزم أخرى. |
| تعليقات وكود زائد | إزالة `allow(dead_code)` والتعليق القديم عن `Bookmarks::places` لأن الدالة مستخدمة بالفعل. تبسيط كتلة إرجاع زائدة في `canonical_key` دون تغيير سلوك المسارات. تصحيح تعليق Header ووصف نسخة console. |

لم تُحذف اختبارات أو فيتشرز متقدمة في هذه المرحلة. الهدف إزالة البقايا المؤكدة
مع بقاء السلوك الحالي. لا يوجد ادعاء بأن هذا الفحص يثبت غياب كل كود زائد محتمل.

## أجزاء تبدو غير مستخدمة لكنها ليست حذفًا آمنًا تلقائيًا

- دوال teardown وإعادة الضبط وفحص طابور العرض يستخدمها اختبار دورة الحياة
  والاختبارات غير المتزامنة؛ بقاؤها له غرض فعلي.
- `IconName::SunMoon` مستخدمة في تبويب Appearance رغم إزالة Auto من قائمة الثيم.
- `preferences/focus.css` يخص تركيز لوحة المفاتيح في الإعدادات؛ وعمليات Focus
  للتنقل بين أجزاء الواجهة لا تمثل Focus Mode الذي أزيل سابقًا.
- أسماء CSS الخاصة بـhighlight.js وKaTeX والتنبيهات تأتي من مكتبات/Markdown
  وقت العرض؛ حذفها يضر تلوين SQL أو عرض محتوى الكتاب.
- واجهات مكتبة برمجية عامة مثل `ipc::validate_path` و`utils::paths::short_name`
  و`utils::image::is_svg_url` لا يظهر لها مستدعٍ في مسار GUI الحالي، لكن بعضها
  يُختبر أو يُصدّر كواجهة مكتبة. بقيت لحين تقرير نطاق إزالة الواجهات المتقدمة.
- فك ترميز إعداد Auto القديم والاختصارات القديمة جزء من توافق البيانات،
  وليس اختيارًا ثالثًا ظاهرًا في الواجهة.

## الفيتشرز المرشحة للتبسيط — لم تُحذف

| الفيتشر | فائدتها الحالية | الاقتراح لاستخدام قراءة كتاب SQL | الترابط الذي يجب مراعاته |
|---|---|---|---|
| Lenses / AI | تشغيل أوامر أو Claude/Codex/Ollama/OpenAI على النص، والتعليق أو الترجمة أو عرض الإجابات. | أولوية أولى للحذف إذا لم تستخدمها. | نقل `RenderedSource` إلى نموذج المستند أولًا؛ تستخدمه القراءة وCopy Document Content، وليس الذكاء الاصطناعي وحده. تنظيف الإعدادات والقوائم والاختصارات والاعتمادات التابعة. |
| MCP | يتيح لبرنامج أو وكيل خارجي فتح الملفات والاستعلام عن الاختيار وتصوير المحتوى. | أولوية ثانية للحذف إن كان الاستخدام يدويًا فقط. | إبقاء IPC اللازم للنسخة الواحدة وفتح الملفات في التطبيق الشغال. عدم حذف `quietmark-lsp` بالكامل لمجرد حذف MCP. |
| تصدير HTML / Embed | إنتاج صفحة HTML مستقلة ودمج القارئ داخل صفحات أخرى. | مرشح للحذف إن لم تحتج تصدير الكتاب. | إبقاء محرك Markdown وأصول العرض المشتركة ومعاينات المحتوى. عزل تعريفات CLI المشتركة مثل ThemeArg قبل إزالة حزمة كاملة. |
| Changes / Baselines | مقارنة المستند بنسخة سابقة وعرض التغييرات. | مرشح للحذف لكتاب تقرؤه فقط. | إزالة التخزين والمقارنات وعلامات الهامش وأوامرها معًا، مع إبقاء تحديث الملف وموضع القراءة والتمييز. |
| Capture / تصدير الصور | تصوير الشاشة أو بلوك أو رسم وحفظه كصورة. | اختياري؛ لا يلزم لنسخ النص أو كود SQL. | بعض أدوات الرسم والنسخ تشترك في كود التصيير؛ لا نحذف الرسم أو عارض الصور بلا تحديد المطلوب. |

القياس المباشر لبعض الوحدات يوضح حجم نطاق التبسيط، وليس وفرًا مضمونًا في EXE:
Lenses/AI في 21 ملفًا بنحو 6,876 سطرًا؛ MCP في 5 ملفات بنحو 1,245 سطرًا؛
Page export في 5 ملفات بنحو 1,317 سطرًا؛ Changes/Baselines في 4 ملفات بنحو
1,148 سطرًا. الأرقام تشمل الاختبارات داخل هذه الملفات، ولا تشمل جميع واجهاتها
وإعداداتها أو الاعتمادات. بعض الكود مشترك ويجب نقله بدل حذفه.

## النواة المقترح الاحتفاظ بها

- فتح ملفات Markdown والتنقل بين ملفات الكتاب والتبويبات.
- العناوين والفهرس والبحث داخل الكتاب وروابط الأقسام والملفات المحلية.
- تلوين أكواد SQL واللغات الأخرى، ونسخ البلوكات، والجداول والصور.
- تحديد النص والنسخ العادي وCopy Document Content.
- Full Screen والهوامش وإخفاء المؤشر والسحب باليد للتمرير.
- الزوم الحالي والافتراضي وCtrl+wheel ومؤشر النسبة المؤقت.
- Light/Dark وإعدادات الخط وحفظ موضع القراءة والمفضلة.
- الطباعة إذا احتجتها. التمييز والملاحظات مفيدان للدراسة؛ أنصح بإبقائهما
  إلى أن تختار خلاف ذلك.

## إعادة الهوية بعد اختيار الاسم

الإصدار سيُضبط إلى **0.1.0** بعد اختيار الاسم وبيانات المؤلف/الناشر. المطلوب
تحديد اسم المؤلف واسم الشركة/الناشر كما تريد ظهورهما، لا افتراضهما من مشروع آخر.

| الموضع | العمل المطلوب |
|---|---|
| `VERSION` وCargo | إصدار العرض ونسخ حزم workspace وقيود المسارات وملفات القفل. لا نغيّر نسخ مكتبات الطرف الثالث. |
| `Dioxus.toml` وAbout | اسم المنتج ووصفه والناشر ومعرّف الحزمة وبيانات العرض، مع إبقاء إشعارات المساهمين/المكونات الأصلية حيث تلزم ضمن المشروع. |
| Windows / GitHub | أسماء EXE والمثبت والـartifacts ومراجع الأيقونات وارتباطات الملفات وأوامر التحقق. تغيير اسم ملف الأيقونة لا يعني إعادة رسم الأيقونة. |
| CLI / IPC | أسماء الأوامر والمعرّفات والبروتوكول بحسب الفيتشرز التي نقرر الاحتفاظ بها، مع تجنّب تعارض نسخة قديمة مع الجديدة. |
| البيانات الحالية | وضع خطة انتقال واضحة لمسارات الإعدادات والتاريخ والمفضلة والملاحظات. تغيير الهوية لا يعني مسح بيانات المستخدم. |
| التوثيق والاختبارات | تحديث الأسماء والأمثلة ومسارات البناء والروابط التي تحددها والـContext، ثم إجراء فحوص البناء والاختبارات من جديد. |

## التحقق بعد التنظيف

| الفحص | النتيجة |
|---|---|
| Frontend: Vitest | 489 اختبارًا في 44 ملفًا، كلها ناجحة. |
| Rust: config/keybindings/Markdown/LSP/types/page | 681 اختبارًا وdoctest ناجحًا. |
| Portable production/model/UI harness | 57 اختبارًا ناجحًا. |
| MCP | 30 اختبارًا ناجحًا بعد حذف الاعتماد المباشر الزائد. |
| المجموع | **1,257 اختبارًا ناجحًا، دون حذف اختبارات.** |
| TypeScript وOxlint وتنسيق Frontend | ناجح. |
| بناء أصول Desktop/Page/Embed والمكتبات | ناجح. |
| تنسيق Rust وClippy للحزم المفحوصة والـportable harness | ناجح. |
| Cargo.lock | التغيير الوحيد حذف tracing من قائمة الاعتمادات المباشرة لـquietmark-mcp. |

البيئة Linux؛ لم يتم بناء EXE أو تشغيل GUI/PowerShell على Windows. يظل تشغيل
Windows workflow واختبار Full Screen والنسخ والزوم وفتح الملفات على Windows
خطوة التحقق الأصلية النهائية. اختبارات DOM تستخدم بيئة محاكاة، وليست اختبار
بكسلات أو أحداث ماوس أصلية على Windows.


---

## Performance follow-up — 2026-12-12 (current addendum)

This section supplements the historical cleanup review above; it does not
rewrite its earlier test counts or claim that the current performance patch has
passed those historical checks.

| Area | Current change | What remains to verify |
|---|---|---|
| Markdown frontmatter | `extract_and_render_frontmatter` returns borrowed `Cow<str>` slices for the document body instead of allocating a copied body `String`. | Run Markdown unit/snapshot tests and compare rendered HTML/source-line behavior, including valid/invalid YAML and no-frontmatter documents. |
| Frontend libraries | highlight.js, KaTeX, Pele and html2canvas are loaded via cached dynamic imports when the relevant feature needs them. | Run full TypeScript/lint/Vitest and verify all rendering/copy/capture flows in WebView2. |
| Asset packaging | Vite emits lazy chunks; Rust generates a recursive JS/CSS manifest and embeds compressed release assets. | Run production Vite build, Rust build/tests, and the installed Windows smoke test; verify that every lazy import resolves in the packaged executable. |
| Metadata/docs | Added root `README.md`, a current performance record, and aligned Context/Design/Build documentation and Cargo packaging comments. | Review documentation against the final release artifact after Windows CI passes. |

No feature was intentionally removed, no language allowlist was intentionally
reduced, and no third-party dependency version was changed for this checkpoint.
The memory benefit is expected to be workload-dependent: unused libraries can
be avoided at startup, but imported JS libraries and decompressed release chunks
remain cached. No before/after RAM benchmark has been performed yet. See
`PERFORMANCE-REMEDIATION-2026-12-12.md` for the exact lifecycle and benchmark
matrix.
