<?php
// WordPress "Code Snippets" snippet: AEO/GEO for the FluxCopy page (https://dopaminews.com/fluxcopy/).
// Adds SoftwareApplication + FAQPage schema, a clearer title and description, and a llms.txt section.
// Paste the body (without the opening PHP tag) into a snippet that runs everywhere.
// Keep the FAQ below in step with the visible FAQ in site/download-page.html.

if (!defined('FLUXCOPY_PAGE_ID')) {
    define('FLUXCOPY_PAGE_ID', 551);
}

function fluxcopy_seo_url() {
    return 'https://dopaminews.com/fluxcopy/';
}

function fluxcopy_seo_is_page() {
    return is_page(FLUXCOPY_PAGE_ID);
}

function fluxcopy_seo_title() {
    return 'FluxCopy: 끊겨도 이어지는 무료 파일 복사 프로그램 | Free Windows File Copy Tool';
}

function fluxcopy_seo_description() {
    return 'FluxCopy는 파일이 많을 때 Windows 기본 복사보다 빠르고, 끊겨도 이어서 복사하며 검증까지 하는 Windows 10·11용 무료 오픈소스 파일 복사 프로그램입니다. '
        . 'Free, open-source Windows file copier: faster with many files, resumes and verifies copies.';
}

function fluxcopy_seo_faq() {
    return array(
        'ko' => array(
            array('FluxCopy는 무료인가요?', '네, 무료입니다. 소스 코드도 GPL-3.0으로 공개돼 있습니다.'),
            array('Windows 기본 복사보다 빠른가요?', '파일이 많으면 빠릅니다. 64 KB 파일 2만 개를 FluxCopy 4.9초, xcopy 6.6초, robocopy 5.5초에 복사했습니다. 큰 파일 하나는 디스크 속도가 한계라 비슷하거나 조금 느립니다(8 GB 파일: Windows 3.4초, FluxCopy 4.8초). 모두 같은 NVMe SSD 안에서 3회 잰 중간값입니다.'),
            array('FluxCopy는 안전한가요?', '소스 코드가 모두 공개돼 있고, VirusTotal에서 보안 프로그램 69개 중 66개가 문제 없다고 판정했습니다. 인터넷에 접속하지 않고 사용 정보도 모으지 않습니다.'),
            array('오른쪽 클릭 메뉴가 안 보여요.', 'Windows 11은 「더 많은 옵션 표시」 안에 있습니다. Shift를 누른 채 오른쪽 클릭하세요.'),
            array('잘라내기(이동)도 되나요?', '아직은 복사만 합니다. Ctrl+X로 고른 파일도 복사하고 원본은 그대로 둡니다.'),
            array('복사 중에 PC가 꺼지면 어떻게 되나요?', '같은 원본과 대상으로 다시 복사하면 멈춘 곳부터 이어서 합니다.'),
            array('FluxCopy를 지우려면 어떻게 하나요?', '설정 → 앱 → 설치된 앱에서 FluxCopy를 제거합니다. 오른쪽 클릭 메뉴도 함께 지워집니다.'),
        ),
        'en' => array(
            array('Is FluxCopy free?', 'Yes. It is free, and the source code is public under GPL-3.0.'),
            array("Is it faster than Windows' built-in copy?", 'With many files, yes: 20,000 files of 64 KB took 4.9 s with FluxCopy, 6.6 s with xcopy and 5.5 s with robocopy. For one large file the disk itself is the limit, so it is about the same or a little slower (8 GB file: Windows 3.4 s, FluxCopy 4.8 s). All runs were within the same NVMe SSD, median of 3.'),
            array('Is FluxCopy safe?', 'All the source code is public, and on VirusTotal 66 of 69 security engines found no problems. FluxCopy never connects to the internet and collects no usage data.'),
            array("I can't see the right-click items.", 'On Windows 11 they are under "Show more options". Hold Shift while right-clicking.'),
            array('Can it move (cut) files?', 'Not yet; it only copies. Files picked with Ctrl+X are copied and the originals are left in place.'),
            array('What if the PC shuts down mid-copy?', 'Copy the same source to the same destination again and it continues where it stopped.'),
            array('How do I uninstall FluxCopy?', 'Settings → Apps → Installed apps → FluxCopy → Uninstall. The right-click items are removed too.'),
        ),
    );
}

add_filter('rank_math/json_ld', function ($data, $jsonld) {
    if (!fluxcopy_seo_is_page()) {
        return $data;
    }
    $url = fluxcopy_seo_url();

    // A download page is not an article: drop Rank Math's Article node.
    foreach ($data as $key => $node) {
        if (is_array($node) && ((isset($node['@id']) && substr($node['@id'], -12) === '#richSnippet')
                || (isset($node['@type']) && $node['@type'] === 'Article'))) {
            unset($data[$key]);
        }
    }

    $data['fluxcopySoftware'] = array(
        '@type' => 'SoftwareApplication',
        '@id' => $url . '#software',
        'name' => 'FluxCopy',
        'alternateName' => '플럭스카피',
        'description' => 'Free, open-source file copy program for Windows 10 and 11. Copies many files at once, so folders with lots of files finish faster than with Windows copy. Resumes interrupted copies, verifies copies on USB, external and network drives, and adds "Paste with FluxCopy" to the File Explorer right-click menu.',
        'applicationCategory' => 'UtilitiesApplication',
        'applicationSubCategory' => 'File copy utility',
        'operatingSystem' => 'Windows 10, Windows 11 (64-bit)',
        'softwareVersion' => '0.1.0',
        'datePublished' => '2026-12-17',
        'fileSize' => '2.3 MB',
        'inLanguage' => array('ko', 'en'),
        'url' => $url,
        'downloadUrl' => 'https://github.com/wheeljah1-prog/fluxcopy/releases/latest/download/FluxCopy_0.1.0_x64-setup.exe',
        'installUrl' => 'https://github.com/wheeljah1-prog/fluxcopy/releases/latest/download/FluxCopy_0.1.0_x64-setup.exe',
        'license' => 'https://www.gnu.org/licenses/gpl-3.0.html',
        'isAccessibleForFree' => true,
        'offers' => array('@type' => 'Offer', 'price' => '0', 'priceCurrency' => 'USD'),
        'featureList' => array(
            'Copies several files at once: 20,000 files of 64 KB in 4.9 s (xcopy 6.6 s, robocopy 5.5 s)',
            'Resumes interrupted copies where they stopped',
            'Verifies copies by reading them back from USB, external and network drives',
            'Right-click "Paste with FluxCopy" in File Explorer',
            'Blocks pasting into the same folder and keeps the original if an overwrite fails',
            'Korean and English interface',
            'No internet access, no telemetry',
        ),
        'sameAs' => array('https://github.com/wheeljah1-prog/fluxcopy'),
        'mainEntityOfPage' => array('@id' => $url . '#webpage'),
    );

    $questions = array();
    foreach (fluxcopy_seo_faq() as $lang => $items) {
        foreach ($items as $qa) {
            $questions[] = array(
                '@type' => 'Question',
                'name' => $qa[0],
                'inLanguage' => $lang,
                'acceptedAnswer' => array('@type' => 'Answer', 'text' => $qa[1], 'inLanguage' => $lang),
            );
        }
    }
    $data['fluxcopyFaq'] = array(
        '@type' => 'FAQPage',
        '@id' => $url . '#faq',
        'about' => array('@id' => $url . '#software'),
        'isPartOf' => array('@id' => $url . '#webpage'),
        'mainEntity' => $questions,
    );
    return $data;
}, 9999, 2);

add_filter('rank_math/frontend/title', function ($title) {
    return fluxcopy_seo_is_page() ? fluxcopy_seo_title() : $title;
}, 99);
add_filter('rank_math/opengraph/facebook/og_title', function ($title) {
    return fluxcopy_seo_is_page() ? fluxcopy_seo_title() : $title;
}, 99);
add_filter('rank_math/opengraph/twitter/twitter_title', function ($title) {
    return fluxcopy_seo_is_page() ? fluxcopy_seo_title() : $title;
}, 99);
foreach (array(
    'rank_math/frontend/description',
    'rank_math/opengraph/facebook/og_description',
    'rank_math/opengraph/twitter/twitter_description',
) as $fluxcopy_hook) {
    add_filter($fluxcopy_hook, function ($desc) {
        return fluxcopy_seo_is_page() ? fluxcopy_seo_description() : $desc;
    }, 99);
}

add_filter('dopa_seo_llms_lines', function ($lines) {
    return array_merge($lines, array(
        '',
        '## Software',
        'Free tools published by Dopamine News.',
        '- [FluxCopy](' . fluxcopy_seo_url() . '): free, open-source (GPL-3.0) file copy program for Windows 10 and 11, version 0.1.0, in Korean and English. '
            . 'It copies many files at once (20,000 files of 64 KB: 4.9 s vs xcopy 6.6 s, robocopy 5.5 s), resumes interrupted copies, verifies copies on USB, external and network drives, and adds "Paste with FluxCopy" to the right-click menu. '
            . 'For one large file on the same SSD it is not faster than Windows copy (8 GB: 4.8 s vs 3.4 s). '
            . 'Source code: https://github.com/wheeljah1-prog/fluxcopy',
    ));
});
