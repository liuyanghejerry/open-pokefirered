"""Validate/save/build an actual Studio AI proposal in a disposable project.

Accepts a plan or a completed assistant-job JSON containing `plan`. Never calls
a model, generates images, saves user content, or runs model-supplied code.
"""
import pathlib as _p, sys as _s; _t = _p.Path(__file__).resolve().parents[1]; [_s.path.insert(0, str(_d)) for _d in (_t, _t / 'studio', _t / 'checks', _t / 'tests') if str(_d) not in _s.path]
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


PROBE = r'''
#[cfg(test)]
mod studio_proposal_runtime_probe {
    use super::*;
    #[test]
    fn saved_sequences_execute() {
        let names: Vec<String> = serde_json::from_str(include_str!("studio_proposal_moves.json")).unwrap();
        assert!(!names.is_empty());
        let db = MoveAnimsDb::shared();
        let gfx = firered_data::move_anim_gfx::MoveAnimGfx::shared();
        for name in names {
            for roles in [None, Some([0, 3]), Some([0, 2]), Some([3, 0]), Some([3, 1])] {
                let mut anim = MoveAnim::new(db, &name, true, false, 0).expect("saved animation missing");
                if let Some([actor, target]) = roles {
                    anim.configure_doubles(actor, target, ["CHARMANDER", "SQUIRTLE", "BULBASAUR", "PIKACHU"].map(str::to_owned)).unwrap();
                }
                let mut fb = dotzuki_engine::render::FrameBuffer::new(
                    dotzuki_engine::render_config::RenderConfig::new(240, 160),
                    dotzuki_engine::render::Rgba::BLACK);
                for _ in 0..6000 {
                    anim.tick();
                    for sprite in anim.sprites() {
                        // Palette callbacks deliberately have no drawable bitmap.
                        if sprite.template == "gSimplePaletteBlendSpriteTemplate" { continue; }
                        assert!(crate::battle::draw_anim_sprite(&mut fb, gfx, sprite, 100, 80), "{name}: missing particle bitmap");
                    }
                    if anim.is_done() { break; }
                }
                assert!(anim.is_done(), "{name}: animation never finished");
                assert!(anim.sprites().is_empty(), "{name}: particles leaked");
                assert!(anim.spawn_log.iter().all(|s| !s.default_lifetime), "{name}: unsupported callback fallback");
            }
        }
    }
}
'''


def asset_hashes(root):
    return {str(p.relative_to(root)): hashlib.sha256(p.read_bytes()).hexdigest()
            for p in sorted((root / 'assets').rglob('*')) if p.is_file()}


def isolated_project_context(context_path, root, revision):
    raw = context_path.read_bytes()
    verified = json.loads((root / 'verified-context.json').read_text())
    if verified['context_sha256'] != hashlib.sha256(raw).hexdigest() or verified['assets'] != asset_hashes(root):
        raise ValueError('Isolated context differs from the validated source snapshot')
    context = json.loads(raw)
    context['revision'] = revision
    return context


def extract_plan(value):
    if not isinstance(value, dict):
        raise ValueError('Expected a Studio proposal or completed assistant job')
    if 'plan' in value:
        if value.get('running') or value.get('cancelled') or value.get('error') or value.get('exit_code') != 0:
            raise ValueError('Assistant job has not completed successfully')
        value = value['plan']
    if not isinstance(value, dict) or not isinstance(value.get('operations'), list) or not value['operations']:
        raise ValueError('Proposal must contain operations')
    if any(op.get('tool') == 'image.generate' for op in value['operations']):
        raise ValueError('Resolve image-generation drafts before runtime verification')
    return value


def worker(plan_path, context_path, report_path, scenario_path=None, opponent_probe=False, opponent_hp_probe=False, trainer_lifecycle_probe=False, rematch_probe=False, healing_status_probe=False):
    # This process runs the copied script so module-level ROOT values all point
    # at the isolated project, including modules which cache paths on import.
    expected = os.environ.get('STUDIO_PROPOSAL_ROOT')
    root = Path(__file__).resolve().parents[2]
    if not expected or root != Path(expected).resolve() or not root.parent.name.startswith('.studio-proposal-'):
        raise RuntimeError('Worker must run inside the disposable proposal project')
    import firered_studio as studio
    import studio_content_tools as content
    import studio_authoring as authoring
    plan = extract_plan(json.loads(plan_path.read_text()))
    context = json.loads(context_path.read_text()) if context_path else None
    if context and context.get('table') == 'project' and context.get('id') == 'content':
        # Source revision hashes include absolute paths. Only translate the
        # top-level revision after the parent validated the original snapshot
        # and the worker proves its copied assets are byte-for-byte identical.
        context = isolated_project_context(context_path, root, authoring.read()['revision'])
    preview = content.preview(plan, context)
    if preview['images']:
        raise ValueError('Unresolved image generation is not a saved game asset')
    saved = content.save_batch(preview['drafts'])
    candidates = []
    for draft in preview['drafts']:
        if draft['table'] == 'project':
            for op in draft['value']['operations']:
                if op.get('table') != 'moves':
                    continue
                name, action = op['id'], op['action']
                if action in ('rename', 'delete'):
                    candidates = [n for n in candidates if n != name]
                if action == 'rename':
                    name = op['new_id']
                if action != 'delete' and name not in candidates:
                    candidates.append(name)
    names = [name for name in candidates
             if authoring.record_template('moves', name, name).get('animation_steps')]
    if names:
        source = studio.ROOT / 'crates/firered-app/src/move_anim.rs'
        source.write_text(source.read_text() + PROBE)
        source.with_name('studio_proposal_moves.json').write_text(json.dumps(names))
    if scenario_path:
        from studio_runtime_scenario import validate, RUST_PROBE
        scenario = validate(json.loads(scenario_path.read_text()))
        source = studio.ROOT / 'crates/firered-app/src/game/tests.rs'
        raw = source.read_text()
        source.write_text(raw + '\n' + RUST_PROBE)
        source.with_name('studio_proposal_scenario.json').write_text(json.dumps(scenario))
    extra_probes=[]
    if healing_status_probe:
        from studio_healing_status_probe import install as install_healing
        extra_probes.extend(install_healing(studio.ROOT))
    if opponent_probe:
        from studio_opponent_probe import install
        extra_probes.extend(install(studio.ROOT))
    if opponent_hp_probe:
        from studio_opponent_hp_probe import install as install_hp
        extra_probes.extend(install_hp(studio.ROOT))
    if trainer_lifecycle_probe:
        from studio_trainer_lifecycle_probe import install as install_trainers
        extra_probes.extend(install_trainers(studio.ROOT))
    if rematch_probe:
        from studio_rematch_probe import install as install_rematches
        extra_probes.extend(install_rematches(studio.ROOT))
    report_path.write_text(json.dumps(dict(saved=saved, animation_probes=names, extra_probes=extra_probes,
        gameplay_scenario=bool(scenario_path), proposal_notes=preview['notes']), ensure_ascii=False, indent=2))


def load_generated_save(directory):
    report=json.loads((directory/'report.json').read_text())
    payload=(directory/'scenario-save.json').read_bytes()
    if report.get('status')!='passed' or not report.get('source_assets_unchanged') or report.get('scenario_save_sha256')!=hashlib.sha256(payload).hexdigest():
        raise ValueError('Input must be an unchanged save from a passed isolated scenario')
    if len(payload)>2_000_000 or not isinstance(json.loads(payload),dict):raise ValueError('Invalid generated save fixture')
    return payload


def run(plan_path, output, context_path=None, scenario_path=None, opponent_probe=False, opponent_hp_probe=False, trainer_lifecycle_probe=False, rematch_probe=False, healing_status_probe=False, load_fixture=None):
    original = Path(__file__).resolve().parents[2]
    payload = plan_path.read_bytes()
    extract_plan(json.loads(payload))
    scenario_payload = scenario_path.read_bytes() if scenario_path else None
    if scenario_payload is not None:
        from studio_runtime_scenario import validate
        validate(json.loads(scenario_payload))
    if load_fixture and not scenario_path:raise ValueError("A generated save requires a gameplay scenario")
    fixture_payload=load_generated_save(load_fixture) if load_fixture else None
    output.mkdir(parents=True, exist_ok=False)
    before = asset_hashes(original)
    report = dict(status='running', proposal_sha256=hashlib.sha256(payload).hexdigest(),
                  coverage=['shared proposal validation', 'isolated content save', 'native engine build'],
                  limitations=['Not chapter gameplay, visual-quality, browser or save-compatibility acceptance'])
    context_payload = context_path.read_bytes() if context_path else None
    if context_payload is not None:
        report['context_sha256'] = hashlib.sha256(context_payload).hexdigest()
        source_context = json.loads(context_payload)
        if source_context.get('table') == 'project' and source_context.get('id') == 'content':
            import studio_content_tools as content
            content.preview(extract_plan(json.loads(payload)), source_context)
            if before != asset_hashes(original):
                raise ValueError('Project changed while validating the source context')
    if scenario_payload is not None:
        report['scenario_sha256'] = hashlib.sha256(scenario_payload).hexdigest()
        report['limitations'] = ['Only supplied scenario assertions; not full-game, visual-quality or browser acceptance',
                                'Post-starter test fixture; no actual player save is opened or modified']
    try:
        with tempfile.TemporaryDirectory(prefix='.studio-proposal-', dir=original.parent.parent) as tmp:
            root = Path(tmp) / 'firered'
            root.mkdir()
            for name in ('assets', 'crates', 'tools', 'scripts'):
                shutil.copytree(original / name, root / name,
                                ignore=shutil.ignore_patterns('__pycache__', 'node_modules', 'target'))
            for name in ('Cargo.toml', 'Cargo.lock'):
                shutil.copy2(original / name, root / name)
            if (original / 'third_party').exists():
                (root / 'third_party').symlink_to(original / 'third_party', target_is_directory=True)
            proposal = root / 'proposal.json'
            proposal.write_bytes(payload)
            context = root / 'context.json' if context_path else None
            if context:
                context.write_bytes(context_payload)
                (root / 'verified-context.json').write_text(json.dumps(dict(
                    context_sha256=hashlib.sha256(context_payload).hexdigest(), assets=before)))
            scenario = root / 'scenario.json' if scenario_payload is not None else None
            if scenario:
                scenario.write_bytes(scenario_payload)
            env = dict(os.environ, CARGO_TARGET_DIR=str(original / 'target/studio-proposal-runtime'),
                       STUDIO_PROPOSAL_ROOT=str(root), STUDIO_SCENARIO_OUTPUT=str(output))
            env.pop('STUDIO_SCENARIO_INPUT_SAVE',None)
            if fixture_payload is not None:
                fixture=root/'generated-save.json';fixture.write_bytes(fixture_payload)
                env['STUDIO_SCENARIO_INPUT_SAVE']=str(fixture)
                report['input_save_sha256']=hashlib.sha256(fixture_payload).hexdigest()
            command = [sys.executable, str(root / 'tools/checks' / Path(__file__).name),
                       '--worker', '--proposal', str(proposal), '--output', str(output)]
            if healing_status_probe:
                command += ['--healing-status-probe']
            if opponent_probe:
                command += ['--opponent-status-probe']
            if opponent_hp_probe:
                command += ['--opponent-hp-probe']
            if trainer_lifecycle_probe:
                command += ['--trainer-lifecycle-probe']
            if rematch_probe:
                command += ['--rematch-probe']
            if context:
                command += ['--context', str(context)]
            if scenario:
                command += ['--scenario', str(scenario)]
            with (output / 'save.log').open('w') as log:
                subprocess.run(command, cwd=root, env=env, stdout=log, stderr=subprocess.STDOUT, check=True)
            details = json.loads((output / 'saved.json').read_text())
            report.update(details)
            required = list(details.get('extra_probes',[]))
            if details['animation_probes']:
                required.append('move_anim::studio_proposal_runtime_probe::saved_sequences_execute')
            if scenario:
                required.append('game::tests::studio_proposal_gameplay_scenario')
            cmd = ['cargo', 'test' if required else 'check', '-p', 'firered-app',
                   '--lib', '--no-default-features', '--features', 'audio']
            if required:
                # Capture passing-test diagnostics so eprintln cannot split the result line.
                cmd += ['studio_proposal_', '--', '--test-threads=1']
            report['command'] = cmd
            with (output / 'build.log').open('w') as log:
                subprocess.run(cmd, cwd=root, env=env, stdout=log, stderr=subprocess.STDOUT, check=True)
            log = (output / 'build.log').read_text()
            for name in required:
                if f'test {name} ... ok' not in log:
                    raise RuntimeError(f'Runtime probe was not executed: {name}')
            if details['animation_probes']:
                report['coverage'].append('saved custom animation execution and bitmap loading in single/double roles')
            if healing_status_probe:
                report['coverage'].append('saved conditional healing: single/double real turns, current holder status, consumption, healthy neighbor exclusion and medicine')
            if opponent_probe:
                report['coverage'].append('trusted opponent-status example probes: saved single/double damage gates, neighbor exclusion and medicine effect')
            if opponent_hp_probe:
                report['coverage'].append('trusted opponent-HP example probes: saved single/double HP ranges, neighbor exclusion and medicine effect')
            if rematch_probe:
                report['coverage'].append('trusted AI rematch sample: three actual wins, stages and final repetition, independent progress, JSON save reload')
            if trainer_lifecycle_probe:
                report['coverage'].append('trusted trainer lifecycle example: clone roster, rename script battle, old-save victory/rematch migration, retired trainer removal')
            if scenario:
                report['coverage'].append('data-driven actual-game input scenario; see scenario-trace.json for exact assertions')
            if scenario:
                report['scenario_save_sha256']=hashlib.sha256((output/'scenario-save.json').read_bytes()).hexdigest()
            report['status'] = 'passed'
    except Exception as exc:
        report.update(status='failed', error=str(exc))
        raise
    finally:
        report['source_assets_unchanged'] = before == asset_hashes(original)
        if not report['source_assets_unchanged']:
            report.update(status='failed', error='Source assets changed during verification; inspect concurrent edits')
        (output / 'report.json').write_text(json.dumps(report, ensure_ascii=False, indent=2))
    if report['status'] != 'passed':
        raise RuntimeError(report.get('error', 'Verification failed'))
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--proposal', type=Path, required=True)
    parser.add_argument('--context', type=Path)
    parser.add_argument('--load-fixture', type=Path, help='Passed isolated scenario directory whose generated save should be loaded at startup')
    parser.add_argument('--scenario', type=Path, help='Data-only actual-game input and assertion scenario')
    parser.add_argument('--output', type=Path, required=True, help='New directory for reports and logs')
    parser.add_argument('--opponent-status-probe', action='store_true', help='Run trusted assertions for the ai-opponent-status example after saving')
    parser.add_argument('--opponent-hp-probe', action='store_true', help='Run trusted assertions for the ai-opponent-hp example after saving')
    parser.add_argument('--rematch-probe', action='store_true', help='Run trusted assertions for the ai-rematch example')
    parser.add_argument('--trainer-lifecycle-probe', action='store_true', help='Run trusted assertions for the ai-trainer-lifecycle example')
    parser.add_argument('--healing-status-probe', action='store_true', help='Run trusted ai-healing-status sample assertions')
    parser.add_argument('--worker', action='store_true', help=argparse.SUPPRESS)
    args = parser.parse_args()
    if args.worker:
        worker(args.proposal, args.context, args.output / 'saved.json', args.scenario, args.opponent_status_probe, args.opponent_hp_probe, args.trainer_lifecycle_probe, args.rematch_probe, args.healing_status_probe)
    else:
        print(json.dumps(run(args.proposal.resolve(), args.output.resolve(),
                             args.context.resolve() if args.context else None,
                             args.scenario.resolve() if args.scenario else None, args.opponent_status_probe, args.opponent_hp_probe, args.trainer_lifecycle_probe, args.rematch_probe, args.healing_status_probe, args.load_fixture.resolve() if args.load_fixture else None), ensure_ascii=False, indent=2))


if __name__ == '__main__':
    main()
