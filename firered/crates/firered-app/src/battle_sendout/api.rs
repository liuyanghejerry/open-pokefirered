//! Shared battle resources; single and double bridges declare live admissions.
use super::particles::Pattern;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NativeFlags(pub u32);
impl NativeFlags {
    pub fn trainer(self)->bool {self.0&0x8!=0}
    pub fn double(self)->bool {self.0&1!=0}
    pub fn multi(self)->bool {self.0&0x40!=0}
    pub fn safari(self)->bool {self.0&0x80!=0}
    pub fn ghost(self)->bool {self.0&0x8000!=0}
    pub fn ghost_without_scope(self)->bool {self.ghost()&&self.0&0x2000==0}
    pub fn legendary_frlg(self)->bool {self.0&0x40000!=0}
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PictureKind {RealMon,Ghost}
/// Picture identity is independent of battle stats/species. Type255 replaces
/// only art/palette/Y/form/nickname/healthbox; it never rewrites the Mon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PictureRequest {
    pub species:u16,
    pub species_name:String,
    pub kind:PictureKind,
    pub ot_id:u32,
    pub personality:u32,
    pub form:u8,
    pub side:u8,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppliedPicture {
    pub sprite_id:u8,
    pub image_restart_requested:bool,
}
// AppliedPicture is deliberately not an animation-complete token. The actual
// General_SilphScoped callback/fade owns that gate after calling picture replace.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpriteFunction {
    #[default] Dummy,
    PlayerThrowStart,PlayerThrowTranslate,OpponentThrowStart,LinearTranslate,
    TrainerSlideIn,
    WildMonStart,WildMonSlide,WildMonHealthbox,
    FreePlayerLoadMon,FreeOpponent,WaitBattlerRelease,IdleMon,
    PlayerBallStart,PlayerBallArc,OpponentBallWait,SecondBallWait,ReleaseMon,BallEnd,
    HealthboxSlide,HealthboxDelay,HealthbarFollow,HealthboxOtherFollow,
    ShinyOrbit,ShinyDiagonal,
    EnemyShadow,SetInvisible,
    ParticlePokeDelay,ParticlePoke,ParticleFan,ParticleRepeat,ParticlePremier,
    Capture(super::capture::Callback),
    CapturePlayerInit,CapturePlayerUpdate,
    SafariAnger,
    SimplePaletteBlend,SprayWaterDroplet,SmokeCloud,
    SafariProjectile(super::safari_throw::Projectile),
    FaintPlayerSlide,FaintOpponentStart,FaintOpponentErase,
    PartySummaryBar,PartySummaryBarExit,PartySummaryBallEnter,PartySummaryBallExit,PartySummaryBallFollow,
    GrantingStar,SunlightRay,FlyingSand,Raindrop,HailParticle,HailCrystal,
    HealingBlueStar,AbsorptionOrb,ItemSteal,ItemKnockoff,
}
/// Wrap in field_tasks::Function::Battle(TaskFunction), living in the same
/// Game-owned TaskPool as Wing/ScriptMovement/Boulder/etc. No local Task Vec.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TaskFunction {
    IntroSlide,
    StartPlayerSendout,StartOpponentSendout,DoBall,PlayCry,
    ShinySpawn,ShinyWaitChildren,Particles(Pattern),
    FadeMonToColor,FadeMonToNormal,FadeMonToNormalStep,
    RecallScript,RecallBallEffect,RecallShrink,RecallSubstitute,
    CaptureScript,CaptureWait,CaptureLoad,CaptureFree,CaptureCheck,
    CaptureSpecialRelease,CaptureResetPlayer,
    SafariReactionScript,SafariReactionRotate,SafariReactionImmediate,
    SafariSway,SafariLoopSe,SafariWaitSe,SafariMonBgUpdate,SafariMonBgClear,
    GhostTransform,ShakeMon,StretchMon,AttackerFade,
    FadeToBackground,StaticMonBgClear,GhostGetOut(u8),GhostWave,StatsChange(u8),
    PartySummaryHide,PartySummaryIntroFade,PartySummaryIntroFree,PartySummaryBattleFade,
    BlendBattleAnimPal,Raindrops,PanSe,SandstormBg,Hail,
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Kind {Player,Opponent,Safari}
#[derive(Clone,Copy,Debug,Default,PartialEq,Eq)]
pub enum Controller {
    #[default] RunCommand,
    Initialize,GetMonData,
    Dummy,TryShinyHealthbox,WaitShinyHealthbox,DelayEnd,SafariHealthbox,
    // The actual Battle Message controller owns this command's exec bit.
    WaitTextPrinter,
    // Normal-battle callbacks are owned by Battle's actual healing director.
    MoveAnimation,HealthBarUpdate,SetMonData,StatusIcon,
    SwitchIn(super::switch_in::Phase),
    ReturnToBall(super::return_to_ball::Phase),
    HpBarStep,
    Faint(super::faint::Phase),
    DrawPartySummary,WaitPartySummary,
    TrainerSlide,
    WildMonShiny,
    GeneralAnimationStart(super::GeneralAnimation,u8),GeneralAnimationWait,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Healthbox {
    pub ball_active:bool,pub tried_shiny:bool,pub finished_shiny:bool,pub special_active:bool,
    pub intro_delay:u8,pub party_summary_shown:bool,
    pub party_summary_delay:u8,pub opponent_party_summary_delay:u8,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AnimationData {pub intro_active:bool,pub num_ball_particles:u8}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MonHandle {pub side:u8,pub party_slot:u8}
impl MonHandle {
    /// Typed portable pointer encoding in original task data3/4 words. Resolve
    /// to LIVE actual party fields at each native call; no stored Mon snapshot.
    pub fn words(self)->[i16;2] {[i16::from(self.side),i16::from(self.party_slot)]}
    pub fn from_words(words:[i16;2])->Self {Self{side:words[0] as u8,party_slot:words[1] as u8}}
}
