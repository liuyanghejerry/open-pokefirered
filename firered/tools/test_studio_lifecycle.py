"""Creating lifecycle scripts for a staged map must carry its new parent map."""
import unittest
import studio_content_tools as content
import studio_lifecycle_fixture as fixture
import test_studio_new_game as setup
class LifecycleTests(unittest.TestCase):
 setUp=setup.NewGameTests.setUp
 tearDown=setup.NewGameTests.tearDown
 def test_hooks_on_pending_map_promote_parent_and_related_new_text(self):
  plan=fixture.plan();context=content.preview(dict(operations=plan['operations'][:2]));proposal=content.preview(dict(operations=plan['operations'][2:]),dict(drafts=context['drafts']));keys={(d['table'],d['id']) for d in proposal['drafts']}
  self.assertIn(('maps',fixture.MAP),keys);self.assertIn(('texts','Studio_Lifecycle_Text'),keys)
  content.save_batch(proposal['drafts'])
if __name__=='__main__':unittest.main()
