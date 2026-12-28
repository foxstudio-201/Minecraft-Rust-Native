import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.core.*;
import net.minecraft.resources.Identifier;
import net.minecraft.world.level.*;
import net.minecraft.world.level.block.*;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.properties.BlockStateProperties;
import net.minecraft.world.level.material.*;
import net.minecraft.client.renderer.block.*;
import net.minecraft.client.renderer.chunk.ChunkSectionLayer;
import net.minecraft.client.renderer.texture.*;
import net.minecraft.client.resources.metadata.animation.FrameSize;
import net.minecraft.client.resources.model.sprite.Material;
import net.minecraft.client.model.geom.builders.UVPair;
import com.mojang.blaze3d.platform.NativeImage;
import java.util.*;
import java.lang.reflect.*;
import java.io.*;
public class SlabQuadOracle{
 static class Sprite extends TextureAtlasSprite{Sprite(String n,int size,int x){super(Identifier.withDefaultNamespace("qa_atlas"),new SpriteContents(Identifier.withDefaultNamespace(n),new FrameSize(size,size),new NativeImage(size,size,true)),128,64,x,0,0);}}
 static BlockState cell(int c){if(c==0)return Blocks.AIR.defaultBlockState();if(c==1)return Blocks.STONE.defaultBlockState();if(c==2)return Blocks.GLASS.defaultBlockState();if(c>=3&&c<19)return Blocks.WATER.defaultBlockState().setValue(BlockStateProperties.LEVEL,c-3);if(c>=19&&c<35)return Blocks.LAVA.defaultBlockState().setValue(BlockStateProperties.LEVEL,c-19);if(c>=35&&c<39)return Blocks.OAK_SLAB.defaultBlockState().setValue(BlockStateProperties.SLAB_TYPE,c<37?net.minecraft.world.level.block.state.properties.SlabType.BOTTOM:net.minecraft.world.level.block.state.properties.SlabType.TOP).setValue(BlockStateProperties.WATERLOGGED,c%2==0);throw new IllegalArgumentException();}
 public static void main(String[] args)throws Exception {SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var bind=Holder.Reference.class.getDeclaredMethod("bindTags",Collection.class);bind.setAccessible(true);for(var b:List.of(Blocks.STONE,Blocks.GLASS,Blocks.OAK_SLAB))bind.invoke(b.builtInRegistryHolder(),List.of(net.minecraft.tags.BlockTags.BLOCKS_FLUID_FLOW));System.err.println("stone_blocks_flow="+Blocks.STONE.defaultBlockState().is(net.minecraft.tags.BlockTags.BLOCKS_FLUID_FLOW)+" glass_blocks_flow="+Blocks.GLASS.defaultBlockState().is(net.minecraft.tags.BlockTags.BLOCKS_FLUID_FLOW));
  var still=new Material.Baked(new Sprite("qa_still",16,0),false);var flow=new Material.Baked(new Sprite("qa_flow",32,32),false);var overlay=new Material.Baked(new Sprite("qa_overlay",16,96),false);
  var water=new FluidModel(ChunkSectionLayer.TRANSLUCENT,still,flow,overlay,null);var lava=new FluidModel(ChunkSectionLayer.SOLID,still,flow,null,null);var set=new FluidStateModelSet(Map.of(Fluids.WATER,water,Fluids.LAVA,lava),water);var r=new FluidRenderer(set);
  var blocks=new int[27];BlockAndTintGetter view=(BlockAndTintGetter)Proxy.newProxyInstance(SlabQuadOracle.class.getClassLoader(),new Class[]{BlockAndTintGetter.class},(o,m,a)->{return switch(m.getName()){
   case "getBlockState","getFluidState"->{var p=(BlockPos)a[0];int i=(p.getY()+1)*9+(p.getZ()+1)*3+(p.getX()+1);var s=p.getY()<-1||p.getY()>1||Math.abs(p.getX())>1||Math.abs(p.getZ())>1?cell(0):cell(blocks[i]);yield m.getName().equals("getBlockState")?s:s.getFluidState();}
   case "getBrightness"->15;case "cardinalLighting"->CardinalLighting.DEFAULT;case "getBlockTint"->0xffffff;case "getMinY"->-64;case "getHeight"->384;default->throw new UnsupportedOperationException(m.getName());};});
  var random=new Random(2641);try(var out=new PrintWriter(args[0])){for(int i=0;i<512;i++){Arrays.fill(blocks,0);if(i<4){Arrays.fill(blocks,0);blocks[13]=i%2==0?36:38;if(i<2)Arrays.fill(blocks,0,9,1);}else{for(int k=0;k<27;k++)blocks[k]=random.nextInt(39);blocks[13]=i%3==0?36:i%3==1?38:3+random.nextInt(32);}out.print("C\t"+i);for(int c:blocks)out.print("\t"+c);out.println();var state=cell(blocks[13]);var velocity=state.getFluidState().getFlow(view,BlockPos.ZERO);out.printf("F\t%016x\t%016x\t%016x%n",Double.doubleToRawLongBits(velocity.x),Double.doubleToRawLongBits(velocity.y),Double.doubleToRawLongBits(velocity.z));r.tesselate(view,BlockPos.ZERO,(layer,x,y,z,q,a,b,c)->{out.print("Q\t"+q.direction().name()+"\t"+a+"\t"+b+"\t"+c);for(int j=0;j<4;j++){var p=q.position(j);long uv=q.packedUV(j);out.printf("\t%08x\t%08x\t%08x\t%08x\t%08x",Float.floatToRawIntBits(p.x()),Float.floatToRawIntBits(p.y()),Float.floatToRawIntBits(p.z()),Float.floatToRawIntBits(UVPair.unpackU(uv)),Float.floatToRawIntBits(UVPair.unpackV(uv)));}out.println();},state,state.getFluidState());}}
 }
}




