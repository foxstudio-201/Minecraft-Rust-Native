import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.core.*;
import net.minecraft.world.level.*;
import net.minecraft.world.level.block.*;
import net.minecraft.world.level.block.state.BlockState;
import net.minecraft.world.level.block.state.properties.*;
import net.minecraft.world.level.material.*;
import net.minecraft.tags.*;
import net.minecraft.core.registries.BuiltInRegistries;
import java.io.*;import java.util.*;import java.lang.reflect.*;
public class FluidSpreadOracle {
 static BlockState state(int i){if(i==0)return Blocks.AIR.defaultBlockState();if(i==1)return Blocks.STONE.defaultBlockState();if(i==2)return Blocks.GLASS.defaultBlockState();if(i<19)return Blocks.WATER.defaultBlockState().setValue(BlockStateProperties.LEVEL,i-3);if(i<35)return Blocks.LAVA.defaultBlockState().setValue(BlockStateProperties.LEVEL,i-19);if(i<38)return Blocks.OAK_SLAB.defaultBlockState().setValue(BlockStateProperties.SLAB_TYPE,new SlabType[]{SlabType.BOTTOM,SlabType.TOP,SlabType.DOUBLE}[i-35]);int k=i-38;return Blocks.OAK_STAIRS.defaultBlockState().setValue(BlockStateProperties.HORIZONTAL_FACING,new Direction[]{Direction.NORTH,Direction.EAST,Direction.SOUTH,Direction.WEST}[k%4]).setValue(BlockStateProperties.HALF,k/4%2==0?Half.BOTTOM:Half.TOP).setValue(BlockStateProperties.STAIRS_SHAPE,new StairsShape[]{StairsShape.STRAIGHT,StairsShape.INNER_LEFT,StairsShape.INNER_RIGHT,StairsShape.OUTER_LEFT,StairsShape.OUTER_RIGHT}[k/8]);}
 public static void main(String[]a)throws Exception{SharedConstants.tryDetectVersion();Bootstrap.bootStrap();var bind=Holder.Reference.class.getDeclaredMethod("bindTags",Collection.class);bind.setAccessible(true);bind.invoke(BuiltInRegistries.FLUID.wrapAsHolder(Fluids.WATER),List.of(FluidTags.WATER));bind.invoke(BuiltInRegistries.FLUID.wrapAsHolder(Fluids.LAVA),List.of(FluidTags.LAVA));
 var wall=FlowingFluid.class.getDeclaredMethod("canPassThroughWall",Direction.class,BlockGetter.class,BlockPos.class,BlockState.class,BlockPos.class,BlockState.class);wall.setAccessible(true);
 BlockState[] active={state(0),state(0)};BlockPos[] pos={BlockPos.ZERO,BlockPos.ZERO};BlockGetter view=(BlockGetter)Proxy.newProxyInstance(FluidSpreadOracle.class.getClassLoader(),new Class[]{BlockGetter.class},(o,m,b)->switch(m.getName()){case "getBlockState","getFluidState"->{BlockPos p=(BlockPos)b[0];var s=p.equals(pos[0])?active[0]:p.equals(pos[1])?active[1]:state(0);yield m.getName().equals("getBlockState")?s:s.getFluidState();}case "getMinY"->-64;case "getHeight"->384;default->throw new UnsupportedOperationException(m.getName());});
 try(var out=new PrintWriter(a[0])){for(int x=0;x<78;x++)for(int y=0;y<78;y++)for(var d:Direction.values()){active[0]=state(x);active[1]=state(y);pos[0]=BlockPos.ZERO;pos[1]=pos[0].relative(d);boolean pass=(boolean)wall.invoke(null,d,view,pos[0],active[0],pos[1],active[1]);out.printf("W\t%d\t%d\t%s\t%b%n",x,y,d.name(),pass);}
 for(int x=3;x<35;x++)for(int y=3;y<35;y++)for(int top:new int[]{0,3,19})for(var d:Direction.values()){active[0]=state(x);active[1]=state(top);pos[0]=BlockPos.ZERO;pos[1]=pos[0].above();boolean replace=active[0].getFluidState().canBeReplacedWith(view,BlockPos.ZERO,state(y).getFluidState(),d);out.printf("R\t%d\t%d\t%d\t%s\t%b%n",x,y,top,d.name(),replace);}}
 }
}
