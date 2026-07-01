#!/bin/bash
# Package PanguAgent for HarmonyOS (HAP)
set -e

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_DIR="$(cd "$SCRIPT_DIR/../.." && pwd)"
DIST_DIR="$PROJECT_DIR/dist"
VERSION=$(grep '^version' "$PROJECT_DIR/Cargo.toml" | head -1 | sed 's/.*= *"\(.*\)"/\1/')
[ -z "$VERSION" ] && VERSION="0.1.0"

echo "Packaging PanguAgent v${VERSION} for HarmonyOS..."

mkdir -p "$DIST_DIR/harmonyos"

# Create HAP package structure for HarmonyOS
HAP_DIR="$DIST_DIR/harmonyos/pangu-agent"
mkdir -p "$HAP_DIR/entry/src/main/ets/default"
mkdir -p "$HAP_DIR/entry/src/main/resources/base/element"
mkdir -p "$HAP_DIR/entry/src/main/resources/base/media"
mkdir -p "$HAP_DIR/entry/src/main/resources/base/profile"
mkdir -p "$HAP_DIR/entry/src/main/resources/rawfile/libs"

# Create module.json5
cat > "$HAP_DIR/entry/src/main/module.json5" << EOF
{
  "module": {
    "name": "pangu-agent",
    "type": "entry",
    "description": "PanguAgent - AI Agent Runtime",
    "mainElement": "MainAbility",
    "deviceTypes": ["phone", "tablet", "2in1"],
    "deliveryWithInstall": true,
    "installationFree": false,
    "pages": "$profile:main_pages",
    "abilities": [
      {
        "name": "MainAbility",
        "srcEntry": "./ets/default/Ability.ts",
        "description": "PanguAgent Main Ability",
        "icon": "$media:icon",
        "label": "$string:app_name",
        "startWindowIcon": "$media:icon",
        "startWindowBackground": "#FFFFFF",
        "visible": true
      }
    ]
  }
}
EOF

# Create build-profile.json5
cat > "$HAP_DIR/build-profile.json5" << EOF
{
  "apiType": "stageMode",
  "buildOption": {
    "arkTool": {
      "obfuscation": {
        "ruleOptions": {}
      }
    }
  },
  "targets": [
    {
      "name": "default",
      "runtimeOS": "HarmonyOS"
    }
  ]
}
EOF

# Create app.json5
cat > "$HAP_DIR/AppScope/app.json5" << EOF
{
  "app": {
    "bundleName": "dev.pangu-agent",
    "vendor": "PanguAgent",
    "versionCode": 1,
    "versionName": "${VERSION}",
    "minAPIVersion": 12,
    "targetAPIVersion": 12,
    "car": {
      "minAPIVersion": 12
    },
    "tablet": {
      "minAPIVersion": 12
    }
  }
}
EOF

# Create basic Ability.ts
cat > "$HAP_DIR/entry/src/main/ets/default/Ability.ts" << EOF
import UIAbility from '@ohos.app.ability.UIAbility';
import hilog from '@ohos.hilog';
import window from '@ohos.window';

export default class MainAbility extends UIAbility {
  onCreate(want, launchParam) {
    hilog.isLoggable(0x0000, 'INFO', 'PanguAgent');
    hilog.info(0x0000, 'PanguAgent', '%{public}s', 'MainAbility onCreate');
  }

  onDestroy() {
    hilog.info(0x0000, 'PanguAgent', '%{public}s', 'MainAbility onDestroy');
  }

  onWindowStageCreate(windowStage: window.WindowStage) {
    hilog.info(0x0000, 'PanguAgent', '%{public}s', 'MainAbility onWindowStageCreate');
    windowStage.loadContent('pages/Index', (err, data) => {
      if (err.code) {
        hilog.error(0x0000, 'PanguAgent', 'Failed to load content. Cause: %{public}s', JSON.stringify(err));
        return;
      }
      hilog.info(0x0000, 'PanguAgent', 'Succeeded in loading content.');
    });
  }

  onWindowStageDestroy() {
    hilog.info(0x0000, 'PanguAgent', '%{public}s', 'MainAbility onWindowStageDestroy');
  }

  onForeground() {
    hilog.info(0x0000, 'PanguAgent', '%{public}s', 'MainAbility onForeground');
  }

  onBackground() {
    hilog.info(0x0000, 'PanguAgent', '%{public}s', 'MainAbility onBackground');
  }
}
EOF

# Create main_pages profile
mkdir -p "$HAP_DIR/entry/src/main/resources/base/profile"
cat > "$HAP_DIR/entry/src/main/resources/base/profile/main_pages.json" << EOF
{
  "src": ["pages/Index"]
}
EOF

# Create string.json
cat > "$HAP_DIR/entry/src/main/resources/base/element/string.json" << EOF
{
  "string": [
    {
      "name": "app_name",
      "value": "PanguAgent"
    },
    {
      "name": "description_main",
      "value": "Open-source cross-platform AI Agent runtime framework"
    }
  ]
}
EOF

# Package as HAP
cd "$DIST_DIR/harmonyos"
if command -v zip &> /dev/null; then
    cd pangu-agent
    zip -r "../pangu-agent-release.hap" entry AppScope 2>/dev/null || true
    cd ..
fi

echo "✓ HarmonyOS packaging complete: $DIST_DIR/harmonyos/"
ls -la "$DIST_DIR/harmonyos/"
