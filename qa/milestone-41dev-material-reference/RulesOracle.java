import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.data.registries.VanillaRegistries;
import net.minecraft.core.registries.*;
import net.minecraft.resources.*;
import net.minecraft.world.level.biome.*;
import net.minecraft.world.level.levelgen.*;
import net.minecraft.world.level.levelgen.densityfunction.*;
import net.minecraft.world.level.levelgen.material.*;
import net.minecraft.world.level.levelgen.material.rule.*;
import java.io.*;
import java.util.*;
public class RulesOracle{
 public static void main(String[] args)throws Exception{
  SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var lookup=VanillaRegistries.createWorldLookup();var settings=lookup.lookupOrThrow(Registries.NOISE_SETTINGS).getOrThrow(NoiseGeneratorSettings.OVERWORLD).value();var plain=lookup.lookupOrThrow(Registries.BIOME).getOrThrow(Biomes.PLAINS);var rules=lookup.lookupOrThrow(Registries.MATERIAL_RULE);String[] names={"bedrock_floor","overworld/copper_ore_vein","overworld/iron_ore_vein","overworld/underground"};
  try(var out=new PrintWriter(args[0])){for(long seed:new long[]{0L,2641L,-2641L}){
   var state=RandomState.createForTesting(lookup.lookupOrThrow(Registries.NOISE),seed,settings);
   for(int[] c:new int[][]{{-1,0},{0,0},{0,1},{-13,-15},{6,7},{20,-34},{-30,27}}){int x0=c[0]*16,z0=c[1]*16;var volume=new DensityVolume(16,384,16,x0,-64,z0);var context=SamplerContext.builder().useBufferArena(new DensityBufferPool(10)).enableCaches().build();var ruleCtx=new MaterialRuleContext(state.materialSystem(),state,volume,state.samplersWithContext(context),(x,y,z)->plain,Set.of(plain));
    RuleEvaluator[] eval=new RuleEvaluator[4];for(int i=0;i<4;i++)eval[i]=rules.getOrThrow(ResourceKey.create(Registries.MATERIAL_RULE,Identifier.withDefaultNamespace(names[i]))).value().compile(ruleCtx);
    int step=seed==2641 && c[0]==0 && c[1]==0?1:2;for(int x=x0;x<x0+16;x+=step)for(int z=z0;z<z0+16;z+=step){ruleCtx.updateXZ(x,z,0,0);for(int y=-64;y<=51;y++){ruleCtx.updateY(1,1,Integer.MIN_VALUE,y);out.printf("%d\t%d\t%d\t%d",seed,x,y,z);for(var e:eval){var b=e.tryApply(x,y,z);out.print("\t"+(b==null?"-":BuiltInRegistries.BLOCK.getKey(b.getBlock())));}out.println();}}
   }
  }}
 }
}
