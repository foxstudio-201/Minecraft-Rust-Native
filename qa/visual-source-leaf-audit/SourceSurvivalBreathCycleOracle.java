import net.minecraft.core.BlockPos;
import java.io.*;import java.util.*;import java.nio.file.*;import java.lang.reflect.*;import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.gametest.framework.GameTestServer;import net.minecraft.server.packs.repository.ServerPacksSource;import net.minecraft.world.level.storage.*;import net.minecraft.server.level.*;import net.minecraft.world.level.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.gamerules.GameRules;import net.minecraft.world.entity.*;import net.minecraft.world.phys.*;import net.minecraft.tags.FluidTags;
// Original source controlled ServerPlayer movement and air/HUD sampling: not a client travel or legal-placement fixture.
public class SourceSurvivalBreathCycleOracle {
 public static void main(String[]a)throws Exception{
 Locale.setDefault(Locale.ROOT);SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var uf=sun.misc.Unsafe.class.getDeclaredField("theUnsafe");uf.setAccessible(true);var u=(sun.misc.Unsafe)uf.get(null);var mode=ServerPlayerGameMode.class.getDeclaredMethod("setGameModeForPlayer",GameType.class,GameType.class);mode.setAccessible(true);
 var acc=LevelStorageSource.createDefault(Path.of(a[1])).createAccess("synthetic-source-survival-breath-cycle");var srv=GameTestServer.create(Thread.currentThread(),acc,ServerPacksSource.createPackRepository(acc),Optional.empty(),false,1);var init=GameTestServer.class.getDeclaredMethod("initServer");init.setAccessible(true);init.invoke(srv);var w=srv.overworld();w.getChunk(0,0);w.getGameRules().set(GameRules.NATURAL_HEALTH_REGENERATION,false,srv);w.getGameRules().set(GameRules.SHOW_DEATH_MESSAGES,false,srv);w.getGameRules().set(GameRules.KEEP_INVENTORY,true,srv);
 // Water two blocks deep: feet 160.20 standing eye 161.82 wet, feet 160.40 eye162.02 dry, body still in source water.
 for(int x=5;x<=11;x++)for(int y=159;y<=164;y++)for(int z=5;z<=11;z++){var st=y==159?Blocks.STONE.defaultBlockState():((y==160||y==161)&&x>=7&&x<=9&&z>=7&&z<=9?Blocks.WATER.defaultBlockState():Blocks.AIR.defaultBlockState());SourceSurvivalFluidDamageOracle.raw(w,new BlockPos(x,y,z),st);}
 var hud=Class.forName("net.minecraft.client.gui.Hud");var bubble=hud.getDeclaredMethod("getCurrentAirSupplyBubble",int.class,int.class,int.class);bubble.setAccessible(true);var delay=hud.getDeclaredMethod("getEmptyBubbleDelayDuration",int.class,boolean.class);delay.setAccessible(true);
 int[][] cases={{300,-1,0},{300,100,1},{300,100,5},{300,290,5},{300,310,5},{15,10,3},{300,100,25}};
 try(var out=new PrintWriter(a[0])){SourceSurvivalFluidDamageOracle.out=out;for(int c=0;c<cases.length;c++){int initAir=cases[c][0],start=cases[c][1],length=cases[c][2];int end=initAir==15?100:460;
 var p=new SourceSurvivalFluidDamageOracle.Probe(srv,w,c);p.connection=(SourceSurvivalFluidDamageOracle.Sink)u.allocateInstance(SourceSurvivalFluidDamageOracle.Sink.class);mode.invoke(p.gameMode,GameType.SURVIVAL,GameType.SURVIVAL);p.setNoGravity(true);p.setHealth(20);p.setAirSupply(initAir);p.setDeltaMovement(Vec3.ZERO);p.setPos(8.5,160.2,8.5);p.setOnGround(false);p.getRandom().setSeed(2641);
 out.printf("C\t%d\t%d\t%d\t%d\t%d%n",c,initAir,start,length,end);
 for(int t=1;t<=end;t++){p.step=t;int preAir=p.getAirSupply();p.tickCount++;p.tick();boolean breath=start>=0&&t>=start&&t<start+length;double target=breath?160.4:160.2;double dy=target-p.getY();var old=p.position();if(p.isAlive()){p.move(MoverType.SELF,new Vec3(0,dy,0));var mv=p.position().subtract(old);p.setOnGroundWithMovement(false,mv);p.updateFallDistanceAndCheckFallDamageForClientControlledEntity(mv,false);}p.doTick();
 int air=p.getAirSupply(),max=p.getMaxAirSupply(),clamped=Math.clamp(air,0,max);boolean eye=p.isEyeInFluid(FluidTags.WATER),body=p.isInWater();int full=(Integer)bubble.invoke(null,clamped,max,-2),any=(Integer)bubble.invoke(null,clamped,max,0),d=(Integer)delay.invoke(null,clamped,eye),empty=10-(Integer)bubble.invoke(null,clamped,max,d);
 out.printf("T\t%d\t%d\t%b\t%.12f\t%.12f\t%.12f\t%b\t%b\t%.17g\t%d\t%d\t%s\t%d\t%d\t%d\t%d\t%d\t%d\t%d\t%d%n",c,t,breath,p.getY(),p.getEyeY(),p.getDeltaMovement().y,body,eye,p.getFluidHeight(FluidTags.WATER),preAir,air,p.getHealth(),p.damageCooldownTime,p.hurtTime,p.calls,p.accepted,full,any,empty,d);if(p.isRemoved())break;
 }
 }out.printf("END\t%d%n",cases.length);}
 System.exit(0);
 }
}

