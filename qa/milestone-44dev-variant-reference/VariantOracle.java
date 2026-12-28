import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.core.BlockPos;
import net.minecraft.world.level.block.Blocks;
import net.minecraft.util.RandomSource;
import java.io.*;
public class VariantOracle{public static void main(String[] args)throws Exception{SharedConstants.tryDetectVersion();Bootstrap.bootStrap();try(var out=new PrintWriter(args[0])){var state=Blocks.DEEPSLATE.defaultBlockState();var rnd=RandomSource.createThreadLocalInstance(0);for(int i=0;i<2048;i++){int x=(i%67-33)*971,y=(i*17)%384-64,z=((i*127)%83-41)*738;long seed=state.getSeed(new BlockPos(x,y,z));rnd.setSeed(seed);int variant=rnd.nextInt(4);out.printf("%d\t%d\t%d\t%d\t%d%n",x,y,z,seed,variant);}}}}
