import java.nio.file.*;
import java.io.*;import java.lang.reflect.*;import java.util.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.client.*;import net.minecraft.client.gui.*;import net.minecraft.client.gui.components.BossHealthOverlay;import net.minecraft.client.multiplayer.ClientLevel;import net.minecraft.client.player.LocalPlayer;import net.minecraft.client.renderer.Projection;import net.minecraft.client.renderer.fog.*;import net.minecraft.world.attribute.*;import net.minecraft.world.level.*;import net.minecraft.world.level.biome.*;import net.minecraft.world.level.dimension.BuiltinDimensionTypes;import net.minecraft.data.registries.VanillaRegistries;import net.minecraft.core.*;import net.minecraft.core.registries.Registries;import net.minecraft.world.Difficulty;import net.minecraft.world.phys.Vec3;import net.minecraft.world.level.material.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.world.effect.*;import net.minecraft.tags.TagKey;import org.joml.Vector3f;
public class SourceWaterloggedCameraOracle {
 static class FixtureLevel extends ClientLevel{
  Map<BlockPos,BlockState> states;Holder<Biome> current;
  FixtureLevel(){super(null,null,null,null,0,0,null,0);}
  @Override public BlockState getBlockState(BlockPos p){return states.getOrDefault(p,Blocks.AIR.defaultBlockState());}
  @Override public FluidState getFluidState(BlockPos p){return getBlockState(p).getFluidState();}
  @Override public Holder<Biome> getBiome(BlockPos p){return current;}
 }
 static class FixturePlayer extends LocalPlayer{
  boolean water,spectator,fire;
  FixturePlayer(){super(null,null,null,null,null,null,false,null,null);}
  @Override public boolean isEyeInFluid(TagKey<Fluid> t){return water;}
  @Override public boolean isSpectator(){return spectator;}
  @Override public boolean hasEffect(Holder<MobEffect> e){return fire&&e==MobEffects.FIRE_RESISTANCE;}
 }
 static Field f(Class<?> c,String n)throws Exception{var x=c.getDeclaredField(n);x.setAccessible(true);return x;}
 @SuppressWarnings({"rawtypes","unchecked"}) static void attr(EnvironmentAttributeProbe p,EnvironmentAttribute a,Object v)throws Exception{p.getValue(a,1f);var m=(Map)f(EnvironmentAttributeProbe.class,"valueProbes").get(p);var x=m.get(a);f(x.getClass(),"lastValue").set(x,v);f(x.getClass(),"newValue").set(x,v);}
 public static void main(String[]args)throws Throwable{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var u=(sun.misc.Unsafe)f(sun.misc.Unsafe.class,"theUnsafe").get(null);
  var client=(Minecraft)u.allocateInstance(Minecraft.class);f(Minecraft.class,"instance").set(null,client);var options=(Options)u.allocateInstance(Options.class);f(Minecraft.class,"options").set(client,options);
  var range=(OptionInstance<?>)u.allocateInstance(OptionInstance.class);f(Options.class,"cloudRange").set(options,range);f(OptionInstance.class,"value").set(range,128);
  var fov=(OptionInstance<?>)u.allocateInstance(OptionInstance.class);f(Options.class,"fov").set(options,fov);
  var gui=(Gui)u.allocateInstance(Gui.class);var hud=(Hud)u.allocateInstance(Hud.class);var boss=(BossHealthOverlay)u.allocateInstance(BossHealthOverlay.class);f(Minecraft.class,"gui").set(client,gui);f(Gui.class,"hud").set(gui,hud);f(Hud.class,"bossOverlay").set(hud,boss);f(BossHealthOverlay.class,"events").set(boss,new LinkedHashMap<>());
  var level=(FixtureLevel)u.allocateInstance(FixtureLevel.class);level.states=new HashMap<>();
  var look=VanillaRegistries.createWorldLookup();f(Level.class,"dimensionTypeRegistration").set(level,look.lookupOrThrow(Registries.DIMENSION_TYPE).getOrThrow(BuiltinDimensionTypes.OVERWORLD));f(ClientLevel.class,"clientLevelData").set(level,new ClientLevel.ClientLevelData(Difficulty.NORMAL,false,false));var bl=look.lookupOrThrow(Registries.BIOME);level.current=bl.getOrThrow(Biomes.PLAINS);
  var camera=new Camera();f(Camera.class,"minecraft").set(camera,client);f(Camera.class,"level").set(camera,level);var projection=(Projection)f(Camera.class,"projection").get(camera);
  var setRotation=Camera.class.getDeclaredMethod("setRotation",float.class,float.class);setRotation.setAccessible(true);
  var setPosition=Camera.class.getDeclaredMethod("setPosition",Vec3.class);setPosition.setAccessible(true);
  var calc=Camera.class.getDeclaredMethod("calculateFogType");calc.setAccessible(true);
  var player=(FixturePlayer)u.allocateInstance(FixturePlayer.class);f(Camera.class,"entity").set(camera,player);
  var probe=camera.attributeProbe();var fog=(FogRenderer)u.allocateInstance(FogRenderer.class);var delta=new DeltaTracker(){public float getGameTimeDeltaTicks(){return 1f;}public float getGameTimeDeltaPartialTick(boolean b){return 1f;}public float getRealtimeDeltaTicks(){return 1f;}};
  try(var out=new PrintWriter(args[0])){
   int count=0;f(OptionInstance.class,"value").set(fov,70);projection.setupPerspective(.05f,2048f,70,1280f,720f);setRotation.invoke(camera,180f,0f);var pos=new BlockPos(0,64,0);
   for(String line:Files.readAllLines(Path.of(args[1]))){var v=line.split("\t");if(!v[1].contains("waterlogged=true"))continue;var state=SourceGroundShadowOuterOracle.parse(v[1]);var fs=state.getFluidState();if(!fs.is(Fluids.WATER))continue;
    for(int above=0;above<3;above++){level.states.clear();level.states.put(pos,state);if(above==1)level.states.put(pos.above(),Blocks.STONE.defaultBlockState());if(above==2)level.states.put(pos.above(),Blocks.WATER.defaultBlockState());float h=fs.getHeightForCamera(level,pos);out.printf(Locale.ROOT,"H\t%s\t%d\t%d\t%.9g%n",v[1],Block.getId(state),above,h);
      for(double ey:new double[]{64.01,64.49,64.5,64.887,64.889,64.999,65.001}){setPosition.invoke(camera,new Vec3(.5,ey,.5));var result=(FogType)calc.invoke(camera);out.printf(Locale.ROOT,"C\t%d\t%d\t%.9g\t%s%n",Block.getId(state),above,ey,result.name());count++;}}
   }System.out.println("Actual source waterlogged camera cases="+count);
  }
 }
}
