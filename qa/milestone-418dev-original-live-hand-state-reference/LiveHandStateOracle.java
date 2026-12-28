import java.io.*;import java.util.*;import java.lang.reflect.*;import sun.misc.Unsafe;import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.core.registries.BuiltInRegistries;import net.minecraft.core.component.DataComponents;import net.minecraft.world.entity.player.Player;import net.minecraft.world.entity.LivingEntity;import net.minecraft.world.entity.EquipmentSlot;import net.minecraft.world.entity.ai.attributes.*;import net.minecraft.core.Holder;import net.minecraft.world.item.*;import net.minecraft.world.item.component.*;import net.minecraft.world.InteractionHand;import net.minecraft.client.player.LocalPlayer;import net.minecraft.client.entity.ClientAvatarState;import net.minecraft.world.phys.Vec3;import net.minecraft.util.Mth;
public class LiveHandStateOracle {
 static class Probe extends LocalPlayer{
  ClientAvatarState state;Vec3 vel;boolean ground,dead,swim;double speed;Probe(){super(null,null,null,null,null,null,false,null,null);}
  public ClientAvatarState avatarState(){return state;}public Vec3 getDeltaMovement(){return vel;}public boolean onGround(){return ground;}public boolean isDeadOrDying(){return dead;}public boolean isSwimming(){return swim;}
  public double getAttributeValue(Holder<Attribute> a){if(a.equals(Attributes.ATTACK_SPEED))return speed;throw new IllegalArgumentException("Unexpected attribute");}
  public void bob(){super.updateBob();}
 }
 static Field field(Class<?> c,String n)throws Exception{var f=c.getDeclaredField(n);f.setAccessible(true);return f;}
 public static void main(String[]args)throws Exception{SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var access=net.minecraft.world.level.storage.LevelStorageSource.createDefault(java.nio.file.Path.of("source-worlds")).createAccess("hand-live-fixture-v2");var server=net.minecraft.gametest.framework.GameTestServer.create(Thread.currentThread(),access,net.minecraft.server.packs.repository.ServerPacksSource.createPackRepository(access),Optional.empty(),false,1);var init=net.minecraft.gametest.framework.GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(server);var u=field(Unsafe.class,"theUnsafe").get(null);var p=(Probe)((Unsafe)u).allocateInstance(Probe.class);
 try(var items=new PrintWriter("source-item-hand-animation-profiles.tsv");var swings=new PrintWriter("source-live-swing-state.tsv");var bobs=new PrintWriter("source-live-bob-state.tsv")){
  double base=Player.createAttributes().build().getBaseValue(Attributes.ATTACK_SPEED);int profiles=0;
  for(var item:BuiltInRegistries.ITEM){var stack=new ItemStack(item);var attack=stack.getAttackAnimation();var use=stack.getInteractAnimation();var mods=stack.getOrDefault(DataComponents.ATTRIBUTE_MODIFIERS,ItemAttributeModifiers.EMPTY);p.speed=Attributes.ATTACK_SPEED.value().sanitizeValue(mods.compute(Attributes.ATTACK_SPEED,base,EquipmentSlot.MAINHAND));float delay=p.getCurrentItemAttackStrengthDelay();
    items.printf(Locale.ROOT,"%s\t%s\t%d\t%s\t%d\t%.17g\t%.9g%n",BuiltInRegistries.ITEM.getKey(item),attack.type(),attack.duration(),use.type(),use.duration(),p.speed,delay);profiles++;
  }
  int n=0;for(int c=0;c<12;c++){var state=new LivingEntity.SwingState();var clazz=state.getClass();var current=field(clazz,"currentSwing");var ticks=field(clazz,"ticks");var old=field(clazz,"oldAnimation");var animation=field(clazz,"animation");
   for(int t=0;t<30;t++){boolean trigger=c<4?t==2:c<8?t>=2&&t<=17:t==2||t==4||t==7||t==12||t==15;boolean left=c>=8&&(t&1)==0;var kind=(c==3||c==7||c==11)?SwingAnimationType.NONE:(c==2||c==6||c==10)?SwingAnimationType.STAB:SwingAnimationType.WHACK;int d=new int[]{6,1,8,0}[c%4];var anim=new SwingAnimation(kind,d);boolean accepted=trigger&&state.startIfAble(left?InteractionHand.OFF_HAND:InteractionHand.MAIN_HAND,anim,d);state.tick();
    var desc=(LivingEntity.SwingDescription)current.get(state);swings.printf(Locale.ROOT,"%d\t%d\t%b\t%b\t%s\t%d\t%b\t%s\t%s\t%d\t%d\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g%n",c,t,trigger,left,kind,d,accepted,desc==null?"none":desc.hand(),desc==null?"none":desc.animation().type(),desc==null?-1:desc.durationTicks(),ticks.getInt(state),old.getFloat(state),animation.getFloat(state),state.getAnimation(0),state.getAnimation(.37f),state.getAnimation(1));n++;
   }
  }
  int bn=0;for(int c=0;c<8;c++){p.state=new ClientAvatarState();for(int t=0;t<24;t++){
    p.ground=(t+c)%5!=2;p.dead=c==7&&t>=16;p.swim=c==6&&t>=9;p.vel=new Vec3(((t*7+c)%11-5)*.031,0.,((t*3+c)%13-6)*.048);
    float dx=((t*3+c)%9-4)*.025f,dz=((t*5+c)%7-3)*.03f;p.state.tick(Vec3.ZERO,p.vel);p.bob();p.state.addWalkDistance(Mth.length(dx,dz)*0.6f);
    bobs.printf(Locale.ROOT,"%d\t%d\t%b\t%b\t%b\t%.17g\t%.17g\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g\t%.9g%n",c,t,p.ground,p.dead,p.swim,p.vel.x,p.vel.z,dx,dz,p.state.getInterpolatedBob(0),p.state.getInterpolatedBob(.37f),p.state.getInterpolatedBob(1),p.state.getBackwardsInterpolatedWalkDistance(0),p.state.getBackwardsInterpolatedWalkDistance(.37f),p.state.getBackwardsInterpolatedWalkDistance(1));bn++;
  }}
  System.out.printf("source_live_hand_default_item_profiles=%d source_SwingState_ticks=%d source_ClientAvatarState_bob_ticks=%d base_attack_speed=%.9g%n",profiles,n,bn,base);
 }
 System.exit(0);
 }
}

