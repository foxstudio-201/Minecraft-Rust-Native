import java.io.*;import java.lang.reflect.*;import java.util.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.client.*;import net.minecraft.client.gui.*;import net.minecraft.client.gui.components.BossHealthOverlay;import net.minecraft.client.multiplayer.ClientLevel;import net.minecraft.client.player.LocalPlayer;import net.minecraft.client.renderer.Projection;import net.minecraft.client.renderer.fog.*;import net.minecraft.world.attribute.*;import net.minecraft.world.level.*;import net.minecraft.world.level.biome.*;import net.minecraft.world.level.dimension.BuiltinDimensionTypes;import net.minecraft.data.registries.VanillaRegistries;import net.minecraft.core.*;import net.minecraft.core.registries.Registries;import net.minecraft.world.Difficulty;import net.minecraft.world.phys.Vec3;import net.minecraft.world.level.material.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.world.effect.*;import net.minecraft.tags.TagKey;import org.joml.Vector3f;
public class FluidFogOracle {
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
   var waterBase=EnvironmentAttributes.WATER_FOG_COLOR.defaultValue();float baseStart=EnvironmentAttributes.WATER_FOG_START_DISTANCE.defaultValue(),baseEnd=EnvironmentAttributes.WATER_FOG_END_DISTANCE.defaultValue();
   out.printf(Locale.ROOT,"D\t%s\t%s\t%s\t%s\t%s%n",waterBase.x(),waterBase.y(),waterBase.z(),baseStart,baseEnd);
   for(var h:bl.listElements().toList()){var map=h.value().getAttributes();var c=map.applyModifier(EnvironmentAttributes.WATER_FOG_COLOR,waterBase);out.printf(Locale.ROOT,"B\t%s\t%s\t%s\t%s\t%s\t%s%n",h.key().identifier().getPath(),c.x(),c.y(),c.z(),map.applyModifier(EnvironmentAttributes.WATER_FOG_START_DISTANCE,baseStart),map.applyModifier(EnvironmentAttributes.WATER_FOG_END_DISTANCE,baseEnd));}
   for(int levelValue=0;levelValue<16;levelValue++)for(int kind=0;kind<2;kind++)for(int above=0;above<3;above++){
    var block=(kind==0?Blocks.WATER:Blocks.LAVA).defaultBlockState().setValue(LiquidBlock.LEVEL,levelValue);level.states.clear();var p=new BlockPos(0,64,0);level.states.put(p,block);
    if(above==1)level.states.put(p.above(),Blocks.STONE.defaultBlockState());if(above==2)level.states.put(p.above(),(kind==0?Blocks.WATER:Blocks.LAVA).defaultBlockState());
    var state=block.getFluidState();out.printf(Locale.ROOT,"H\t%d\t%d\t%d\t%b\t%s%n",kind,levelValue,above,state.getType().getUseCameraPositionForFogDetection(),state.getHeightForCamera(level,p));
   }
   int n=0;
   for(int kind=0;kind<3;kind++)for(int lv:new int[]{0,1,4,7,8,15})for(int above=0;above<3;above++)for(int fv:new int[]{30,70,110})for(float yaw:new float[]{0,45,90,180})for(float pitch:new float[]{-45,0,45})for(double ey:new double[]{64.01,64.5,64.89,64.98,65.01})for(double ex:new double[]{-.02,.02,.5,.98,1.02}){
    var b=kind==2?Blocks.POWDER_SNOW.defaultBlockState():(kind==0?Blocks.WATER:Blocks.LAVA).defaultBlockState().setValue(LiquidBlock.LEVEL,lv);
    level.states.clear();var p=new BlockPos(0,64,0);level.states.put(p,b);if(above==1)level.states.put(p.above(),Blocks.STONE.defaultBlockState());if(above==2&&kind!=2)level.states.put(p.above(),(kind==0?Blocks.WATER:Blocks.LAVA).defaultBlockState());
    f(OptionInstance.class,"value").set(fov,fv);projection.setupPerspective(.05f,2048f,fv,1280f,720f);
    setRotation.invoke(camera,yaw+180f,-pitch);setPosition.invoke(camera,new Vec3(ex,ey,.5));var result=(FogType)calc.invoke(camera);
    out.printf(Locale.ROOT,"C\t%d\t%d\t%d\t%d\t%s\t%s\t%s\t%s\t%s%n",kind,lv,above,fv,yaw,pitch,ex,ey,result.name());n++;
   }
   for(FogType type:new FogType[]{FogType.WATER,FogType.LAVA,FogType.POWDER_SNOW})for(int rd:new int[]{2,3,8,16,32})for(boolean spectator:new boolean[]{false,true})for(boolean fire:new boolean[]{false,true})for(int vision:new int[]{0,1,25,50,99,100,101,300,599,600})for(float y:new float[]{-64f,-63.5f,-48f,64f}){
     player.spectator=spectator;player.fire=fire;player.water=type==FogType.WATER;f(LocalPlayer.class,"waterVisionTime").setInt(player,vision);f(Camera.class,"fogType").set(camera,type);setPosition.invoke(camera,new Vec3(0,y,0));
     attr(probe,EnvironmentAttributes.WATER_FOG_COLOR,new Vector3f(.02f,.3f,.5f));attr(probe,EnvironmentAttributes.WATER_FOG_START_DISTANCE,baseStart);attr(probe,EnvironmentAttributes.WATER_FOG_END_DISTANCE,baseEnd);
     var d=fog.setupFog(camera,rd,delta,0f,level,false);out.printf(Locale.ROOT,"F\t%s\t%d\t%b\t%b\t%d\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s%n",type.name(),rd,spectator,fire,vision,y,player.getWaterVision(),d.environmentalStart,d.environmentalEnd,d.renderDistanceStart,d.renderDistanceEnd,d.skyEnd,d.cloudEnd,d.color.x,d.color.y,d.color.z);
   }
   System.out.println("Source Camera.calculateFogType actual cases="+n);
  }
 }
}
