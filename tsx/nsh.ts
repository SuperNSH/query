import { environmentManager, notifyManager } from "./vendor/query-core/index.js";
import { batch } from "nsh";

environmentManager.setIsServer(() => false);

notifyManager.setBatchNotifyFunction(batch);
