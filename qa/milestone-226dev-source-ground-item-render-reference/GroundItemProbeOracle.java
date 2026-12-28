import net.minecraft.SharedConstants;
import net.minecraft.server.Bootstrap;
import net.minecraft.world.entity.EntityTypes;
public class GroundItemProbeOracle {
public static void main(String[] a) {
SharedConstants.tryDetectVersion(); Bootstrap.bootStrap();
var d=EntityTypes.ITEM.getDimensions();
System.out.println("width="+d.width()+" height="+d.height()+" eyeHeight="+d.eyeHeight()+" eyeHeightBits="+Integer.toUnsignedString(Float.floatToRawIntBits(d.eyeHeight())));
}
}
