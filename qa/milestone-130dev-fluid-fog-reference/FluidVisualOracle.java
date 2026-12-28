import java.io.*;import java.lang.reflect.*;import java.util.*;
import net.minecraft.SharedConstants;import net.minecraft.server.Bootstrap;import net.minecraft.client.*;import net.minecraft.client.multiplayer.ClientLevel;import net.minecraft.client.renderer.BiomeColors;import net.minecraft.client.renderer.block.*;import net.minecraft.core.*;import net.minecraft.core.registries.*;import net.minecraft.data.registries.VanillaRegistries;import net.minecraft.world.level.*;import net.minecraft.world.level.biome.*;import net.minecraft.world.level.block.*;import net.minecraft.world.level.block.state.BlockState;import net.minecraft.world.level.levelgen.*;import net.minecraft.world.level.levelgen.densityfunction.*;import net.minecraft.util.LightCoordsUtil;
public class FluidVisualOracle{
 static class FixtureLevel extends ClientLevel{
   BiomeManager zoom;
   FixtureLevel(){super(null,null,null,null,0,0,null,0);}
   @Override public Holder<Biome> getBiome(BlockPos p){return zoom.getBiome(p);}
 }
 static Field f(Class<?> c,String n)throws Exception{var x=c.getDeclaredField(n);x.setAccessible(true);return x;}
 public static void main(String[]args)throws Throwable{
 SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var u=(sun.misc.Unsafe)f(sun.misc.Unsafe.class,"theUnsafe").get(null);
 var client=(Minecraft)u.allocateInstance(Minecraft.class);f(Minecraft.class,"instance").set(null,client);var options=(Options)u.allocateInstance(Options.class);f(Minecraft.class,"options").set(client,options);var blend=(OptionInstance<?>)u.allocateInstance(OptionInstance.class);f(Options.class,"biomeBlendRadius").set(options,blend);
 var lookup=VanillaRegistries.createWorldLookup();var setting=lookup.lookupOrThrow(Registries.NOISE_SETTINGS).getOrThrow(NoiseGeneratorSettings.OVERWORLD);long seed=2641;var noise=RandomState.createForTesting(lookup.lookupOrThrow(Registries.NOISE),seed,setting.value());var bl=lookup.lookupOrThrow(Registries.BIOME);var list=new MultiNoiseBiomeSourceParameterList(MultiNoiseBiomeSourceParameterList.Preset.OVERWORLD,bl).parameters();var climate=noise.createClimateSampler(SamplerContext.builder().useBufferArena(new DensityBufferPool(10)).enableCaches().build());var zoom=new BiomeManager((x,y,z)->list.findValue(climate.sample(x,y,z)),BiomeManager.obfuscateSeed(seed));var lvl=(FixtureLevel)u.allocateInstance(FixtureLevel.class);lvl.zoom=zoom;
 var fluid=new FluidRenderer(null);var get=FluidRenderer.class.getDeclaredMethod("getLightCoords",BlockAndTintGetter.class,BlockPos.class);get.setAccessible(true);
 var states=new BlockState[2];int[] packed=new int[4];var p0=new BlockPos(0,64,0);
 var proxy=(BlockAndTintGetter)Proxy.newProxyInstance(BlockAndTintGetter.class.getClassLoader(),new Class[]{BlockAndTintGetter.class},(obj,m,a)->{
  int y= a!=null&&a.length>0&&a[a.length-1] instanceof BlockPos p?p.getY()-64:0;int i=Math.clamp(y,0,1);
  return switch(m.getName()){
    case "getBlockState"->states[i];
    case "getBrightness"->a[0]==LightLayer.BLOCK?packed[2*i]:packed[2*i+1];
    case "getRawBrightness"->Math.max(packed[2*i],packed[2*i+1]);
    default->throw new UnsupportedOperationException(m.toString());
  };
 });
 try(var out=new PrintWriter(args[0])){
  for(var h:bl.listElements().toList())out.printf(Locale.ROOT,"B\t%s\t%d%n",h.key().identifier().getPath(),BiomeColors.WATER_COLOR_RESOLVER.getColor(h.value(),0,0));
  var poses=new ArrayList<BlockPos>();poses.add(new BlockPos(0,62,0));poses.add(new BlockPos(8120,62,7408));poses.add(new BlockPos(1417,60,2350));for(int i=0;i<97;i++)poses.add(new BlockPos((i*98761)%20001-10000,(i*23)%90+20,(i*37919)%13001-6500));
  int k=0;for(var p:poses)for(int r:new int[]{0,2,7}){f(OptionInstance.class,"value").set(blend,r);int color=lvl.calculateBlockTint(p,BiomeColors.WATER_COLOR_RESOLVER);out.printf(Locale.ROOT,"T\t%d\t%d\t%d\t%d\t%d\t%d%n",k,p.getX(),p.getY(),p.getZ(),r,color);
   for(int z=p.getZ()-r;z<=p.getZ()+r;z++)for(int x=p.getX()-r;x<=p.getX()+r;x++){var h=zoom.getBiome(new BlockPos(x,p.getY(),z));out.printf(Locale.ROOT,"S\t%d\t%s%n",k,h.unwrapKey().orElseThrow().identifier().getPath());}
   k++;
  }
  for(var a:new BlockState[]{Blocks.WATER.defaultBlockState(),Blocks.LAVA.defaultBlockState(),Blocks.AIR.defaultBlockState(),Blocks.GLOWSTONE.defaultBlockState(),Blocks.POWDER_SNOW.defaultBlockState()})for(var b:new BlockState[]{Blocks.WATER.defaultBlockState(),Blocks.LAVA.defaultBlockState(),Blocks.AIR.defaultBlockState(),Blocks.GLOWSTONE.defaultBlockState()})for(int l=0;l<16;l++)for(int s=0;s<16;s++){states[0]=a;states[1]=b;packed[0]=l;packed[1]=s;packed[2]=(l*7+s*3)&15;packed[3]=(s*11+l)&15;int result=(Integer)get.invoke(fluid,proxy,p0);out.printf(Locale.ROOT,"L\t%s\t%s\t%d\t%d\t%d\t%d\t%d\t%d\t%b\t%b\t%d%n",a.getBlock().builtInRegistryHolder().key().identifier().getPath(),b.getBlock().builtInRegistryHolder().key().identifier().getPath(),packed[0],packed[1],packed[2],packed[3],a.getLightEmission(),b.getLightEmission(),a.emissiveRendering(),b.emissiveRendering(),result);}
 }
 }
}
