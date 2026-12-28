import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.core.*;
import net.minecraft.world.level.block.*;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.properties.BlockStateProperties;
import net.minecraft.world.level.material.*;
import net.minecraft.client.renderer.block.*;
import java.util.*;
import java.lang.reflect.*;
import java.io.*;
public class FluidOracle{
 static BlockState cell(int c){if(c==0)return Blocks.AIR.defaultBlockState();if(c==1)return Blocks.STONE.defaultBlockState();if(c==2)return Blocks.GLASS.defaultBlockState();if(c>=3&&c<19)return Blocks.WATER.defaultBlockState().setValue(BlockStateProperties.LEVEL,c-3);if(c>=19&&c<35)return Blocks.LAVA.defaultBlockState().setValue(BlockStateProperties.LEVEL,c-19);throw new IllegalArgumentException();}
 public static void main(String[] args)throws Exception{SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var r=new FluidRenderer(null);var h=FluidRenderer.class.getDeclaredMethod("getHeight",BlockAndTintGetter.class,Fluid.class,BlockPos.class);h.setAccessible(true);var avg=FluidRenderer.class.getDeclaredMethod("calculateAverageHeight",BlockAndTintGetter.class,Fluid.class,float.class,float.class,float.class,BlockPos.class);avg.setAccessible(true);
  var blocks=new int[18];BlockAndTintGetter view=(BlockAndTintGetter)Proxy.newProxyInstance(FluidOracle.class.getClassLoader(),new Class[]{BlockAndTintGetter.class},(o,m,a)->{var p=(BlockPos)a[0];int i=(p.getY())*9+(p.getZ()+1)*3+(p.getX()+1);var s=p.getY()<0||p.getY()>1||Math.abs(p.getX())>1||Math.abs(p.getZ())>1?cell(0):cell(blocks[i]);return switch(m.getName()){case "getBlockState"->s;case "getFluidState"->s.getFluidState();default->throw new IllegalStateException(m.getName());};});
  try(var out=new PrintWriter(args[0])){for(int c=3;c<35;c++){var f=cell(c).getFluidState();out.printf("%d\t%d\t%b\t%08x%n",c,f.getAmount(),f.isSource(),Float.floatToRawIntBits(f.getOwnHeight()));}}
  var random=new Random(2641);try(var out=new PrintWriter(args[1])){for(int i=0;i<4096;i++){for(int k=0;k<18;k++)blocks[k]=random.nextInt(35);blocks[4]=3+random.nextInt(32);var f=cell(blocks[4]).getFluidState().getType();float center=(float)h.invoke(r,view,f,BlockPos.ZERO);float n=(float)h.invoke(r,view,f,new BlockPos(0,0,-1));float s=(float)h.invoke(r,view,f,new BlockPos(0,0,1));float e=(float)h.invoke(r,view,f,new BlockPos(1,0,0));float w=(float)h.invoke(r,view,f,new BlockPos(-1,0,0));float[] c=new float[4];if(center>=1)Arrays.fill(c,1f);else{c[0]=(float)avg.invoke(r,view,f,center,n,w,new BlockPos(-1,0,-1));c[1]=(float)avg.invoke(r,view,f,center,s,w,new BlockPos(-1,0,1));c[2]=(float)avg.invoke(r,view,f,center,s,e,new BlockPos(1,0,1));c[3]=(float)avg.invoke(r,view,f,center,n,e,new BlockPos(1,0,-1));}for(int x:blocks)out.print(x+"\t");for(float x:c)out.printf("%08x\t",Float.floatToRawIntBits(x));out.println();}}
 }
}
